use super::*;

#[test]
fn concurrent_checks_keep_newer_render_and_snapshot_when_old_result_arrives_last() {
    let f = Fixture::new();
    let edit = f.begin();
    let hash_b = f.write("B");
    let entered = Arc::new(Barrier::new(2));
    let release = Arc::new(Barrier::new(2));
    let e = entered.clone();
    let r = release.clone();
    *f.engine.hook.lock().unwrap() = Some(Box::new(move |_| {
        e.wait();
        r.wait();
    }));
    thread::scope(|scope| {
        let older = scope.spawn(|| f.check(&edit, &hash_b));
        entered.wait();
        let hash_c = f.write("C");
        let newer = f.check(&edit, &hash_c);
        assert!(newer.current);
        release.wait();
        let older = older.join().unwrap();
        assert!(!older.current);
        assert_eq!(
            f.library
                .job_snapshot(older.job.job_id)
                .unwrap()
                .unwrap()
                .bytes(),
            b"B"
        );
        let doc = f.library.get_document(f.doc.document_id).unwrap();
        assert_eq!(doc.last_successful_render.unwrap().source_hash, hash_c);
        f.write("D");
        assert_eq!(
            f.library
                .get_document(f.doc.document_id)
                .unwrap()
                .last_successful_render
                .unwrap()
                .source_hash,
            hash_c
        );
        f.write("C");
        f.commit(&edit, &hash_c).unwrap();
    });
}

#[test]
fn different_documents_can_compile_without_holding_database_lock() {
    let f = Fixture::new();
    let edit = f.begin();
    let hash = f.write("B");
    let other = f
        .library
        .import(
            &f.engine,
            ImportRequest {
                title: "other",
                input: b"other",
                format: InputFormat::Ly,
                confirmation: None,
                author: "test",
            },
            &RunContext::default(),
        )
        .unwrap()
        .document
        .unwrap();
    let other_edit = f
        .library
        .begin_edit(BeginEditRequest {
            document_id: other.document_id,
            base_version_id: other.head_version_id,
            expected_source_hash: &other.source_hash,
            author: "test",
            target_measures: None,
            adopt_workspace: false,
        })
        .unwrap();
    let entered = Arc::new(Barrier::new(2));
    let release = Arc::new(Barrier::new(2));
    let e = entered.clone();
    let r = release.clone();
    *f.engine.hook.lock().unwrap() = Some(Box::new(move |_| {
        e.wait();
        r.wait();
    }));
    thread::scope(|scope| {
        let first = scope.spawn(|| f.check(&edit, &hash));
        entered.wait();
        let result = f
            .library
            .check(
                &f.engine,
                CheckRequest {
                    expect: None,
                    reference: None,
                    document_id: other.document_id,
                    edit_id: Some(other_edit.edit_id),
                    expected_source_hash: &other.source_hash,
                    options: &CompileOptions::default(),
                },
                &RunContext::default(),
            )
            .unwrap();
        assert!(result.current);
        release.wait();
        first.join().unwrap();
    });
}

#[test]
fn restart_preserves_edits_jobs_and_requires_explicit_capability_resume() {
    let f = Fixture::new();
    let edit = f.begin();
    let hash = f.write("B");
    let checked = f.check(&edit, &hash);
    let snapshot = SourceSnapshot::new(f.doc.document_id, b"B".to_vec()).unwrap();
    let queued = f
        .library
        .create_job("preview", Some(f.doc.document_id), Some(&snapshot))
        .unwrap();
    let running = f
        .library
        .create_job("preview", Some(f.doc.document_id), Some(&snapshot))
        .unwrap();
    f.library
        .transition_job(
            running.job_id,
            JobState::Queued,
            JobState::Running,
            "compile",
            None,
            None,
        )
        .unwrap();
    let target = Locator {
        staff_index: 0,
        measure_start: 1,
        measure_end: 2,
        voice: None,
    };
    f.library
        .focus_edit(edit.edit_id, &hash, Some(vec![target]))
        .unwrap();
    let home = f.library.home().to_owned();
    drop(f.library);
    let library = Library::open(&home).unwrap();
    assert!(
        library
            .edit_activity(f.doc.document_id)
            .unwrap()
            .unwrap()
            .focus
            .is_none()
    );
    assert!(library.focus_edit(edit.edit_id, &hash, None).is_err());
    assert_eq!(
        library.get_document(f.doc.document_id).unwrap().edit_state,
        DocumentEditState::Interrupted
    );
    assert_eq!(
        library.get_job(queued.job_id).unwrap().state,
        JobState::Interrupted
    );
    assert_eq!(
        library.get_job(running.job_id).unwrap().state,
        JobState::Interrupted
    );
    assert_eq!(
        library.get_job(checked.job.job_id).unwrap().state,
        JobState::Done
    );
    assert_eq!(
        library
            .job_snapshot(queued.job_id)
            .unwrap()
            .unwrap()
            .bytes(),
        b"B"
    );
    assert_eq!(
        library
            .commit(CommitRequest {
                edit_id: edit.edit_id,
                base_version_id: edit.base_version_id,
                expected_source_hash: &hash,
                summary: "bad"
            })
            .unwrap_err()
            .code,
        ErrorCode::Conflict
    );
    assert_eq!(
        library
            .resume_edit(EditId::new(), edit.base_version_id, &hash, None)
            .unwrap_err()
            .code,
        ErrorCode::NotFound
    );
    let resumed = library
        .resume_edit(edit.edit_id, edit.base_version_id, &hash, None)
        .unwrap();
    assert_eq!(resumed.edit_id, edit.edit_id);
    let focus = resumed.focus.unwrap();
    assert_eq!(focus.source_hash, hash);
    assert!(focus.target_measures.is_empty());
    assert_eq!(
        library
            .commit(CommitRequest {
                edit_id: edit.edit_id,
                base_version_id: edit.base_version_id,
                expected_source_hash: &hash,
                summary: "recheck"
            })
            .unwrap_err()
            .code,
        ErrorCode::CompileFailed
    );
    assert_eq!(fs::read(&f.doc.source_path).unwrap(), b"B");
}

#[test]
fn job_state_changes_are_conditional_and_terminals_are_immutable() {
    let f = Fixture::new();
    let job = f.library.create_job("test", None, None).unwrap();
    let progress = f
        .library
        .transition_job(
            job.job_id,
            JobState::Queued,
            JobState::Queued,
            "waiting",
            None,
            None,
        )
        .unwrap();
    assert_eq!(progress.phase, "waiting");
    assert_eq!(
        f.library
            .transition_job(
                job.job_id,
                JobState::Running,
                JobState::Done,
                "done",
                None,
                None
            )
            .unwrap_err()
            .code,
        ErrorCode::Conflict
    );
    f.library
        .transition_job(
            job.job_id,
            JobState::Queued,
            JobState::Cancelled,
            "cancelled",
            None,
            None,
        )
        .unwrap();
    assert_eq!(
        f.library
            .transition_job(
                job.job_id,
                JobState::Queued,
                JobState::Running,
                "run",
                None,
                None
            )
            .unwrap_err()
            .code,
        ErrorCode::Conflict
    );
    assert_eq!(
        f.library
            .transition_job(
                job.job_id,
                JobState::Cancelled,
                JobState::Running,
                "run",
                None,
                None
            )
            .unwrap_err()
            .code,
        ErrorCode::Conflict
    );
    let edit = f.begin();
    let hash = f.write("B");
    *f.engine.error.lock().unwrap() = Some(AppError::new(ErrorCode::Cancelled, "cancelled"));
    let error = f
        .library
        .check(
            &f.engine,
            CheckRequest {
                expect: None,
                reference: None,
                document_id: f.doc.document_id,
                edit_id: Some(edit.edit_id),
                expected_source_hash: &hash,
                options: &CompileOptions::default(),
            },
            &RunContext::default(),
        )
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Cancelled);
    let id = serde_json::from_value(error.detail.unwrap()["jobId"].clone()).unwrap();
    assert_eq!(f.library.get_job(id).unwrap().state, JobState::Cancelled);
}

#[test]
fn queued_checks_execute_the_persisted_snapshot_after_later_saves() {
    let f = Fixture::new();
    let edit = f.begin();
    let hash = f.write("queued B");
    let job = f
        .library
        .queue_check(CheckRequest {
            expect: None,
            reference: None,
            document_id: f.doc.document_id,
            edit_id: Some(edit.edit_id),
            expected_source_hash: &hash,
            options: &CompileOptions::default(),
        })
        .unwrap();
    assert_eq!(job.state, JobState::Queued);
    assert!(
        !serde_json::to_string(&job)
            .unwrap()
            .contains(&edit.edit_id.to_string())
    );
    f.write("later C");
    let result = f
        .library
        .run_check(&f.engine, job.job_id, &RunContext::default())
        .unwrap();
    assert_eq!(result.job.job_id, job.job_id);
    assert_eq!(result.render.source_hash, hash);
    assert!(!result.current);
    assert_eq!(
        f.library.job_snapshot(job.job_id).unwrap().unwrap().bytes(),
        b"queued B"
    );
    assert_eq!(
        f.library
            .run_check(&f.engine, job.job_id, &RunContext::default())
            .unwrap_err()
            .code,
        ErrorCode::Conflict
    );
    let state = f.library.get_document(f.doc.document_id).unwrap();
    assert_eq!(
        state.last_successful_render.unwrap().source_hash,
        f.doc.source_hash
    );
}
