use super::*;

#[tokio::test]
async fn stop_cancels_queued_work_without_decoding_completed_results() {
    let f = Fixture::new(false).await;
    let job = f.check(f.doc.source_hash.clone());
    let db = rusqlite::Connection::open(f.root.path().join("library.sqlite")).unwrap();
    assert_eq!(
        db.execute("UPDATE jobs SET body = '{}' WHERE state = 'done'", [])
            .unwrap(),
        1
    );
    f.runtime.stop().unwrap();
    assert_eq!(
        f.runtime.library.get_job(job.job_id).unwrap().state,
        JobState::Cancelled
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn queued_snapshots_previews_and_explicit_checks_are_distinct() {
    let mut f = Fixture::new(false).await;
    let old = f.save(b"\\score { { e'1 } }");
    let explicit = f.check(old.clone());
    let preview = f
        .runtime
        .check(
            CheckArgs {
                expect: None,
                reference: None,
                document_id: Some(f.doc.document_id),
                edit_id: None,
                expected_source_hash: old.clone(),
                wait_ms: None,
            },
            true,
        )
        .unwrap();
    let latest = f.save(b"\\score { { f'1 } }");
    let next = f
        .runtime
        .check(
            CheckArgs {
                expect: None,
                reference: None,
                document_id: Some(f.doc.document_id),
                edit_id: None,
                expected_source_hash: latest.clone(),
                wait_ms: None,
            },
            true,
        )
        .unwrap();
    assert_eq!(
        f.runtime.library.get_job(preview.job_id).unwrap().state,
        JobState::Cancelled
    );
    assert_eq!(
        f.runtime.library.get_job(explicit.job_id).unwrap().state,
        JobState::Queued
    );
    f.scheduler = Some(tokio::spawn(f.runtime.clone().schedule()));
    assert_eq!(
        wait_job(&f.runtime, explicit.job_id).await.state,
        JobState::Done
    );
    assert_eq!(
        wait_job(&f.runtime, next.job_id).await.state,
        JobState::Done
    );
    assert!(f.engine.seen.lock().unwrap().contains(&old));
    assert_eq!(
        f.runtime
            .library
            .get_document(f.doc.document_id)
            .unwrap()
            .last_successful_render
            .unwrap()
            .source_hash,
        latest
    );
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn global_limit_same_document_serialization_and_cancel_cleanup() {
    let f = Fixture::new(true).await;
    let mut docs = vec![f.doc.clone()];
    for i in 0..2 {
        docs.push(
            f.runtime
                .library
                .import(
                    f.engine.as_ref(),
                    ImportRequest {
                        title: &format!("doc{i}"),
                        input: SOURCE,
                        format: InputFormat::Ly,
                        confirmation: None,
                        author: "test",
                    },
                    &ossia_engine::RunContext::default(),
                )
                .unwrap()
                .document
                .unwrap(),
        );
    }
    f.engine.peak.store(0, Ordering::SeqCst);
    f.engine.hold.store(true, Ordering::Release);
    let first = f.check(f.doc.source_hash.clone());
    let second = f.check(f.doc.source_hash.clone());
    let mut jobs = vec![first.clone(), second.clone()];
    for doc in docs.iter().skip(1) {
        jobs.push(
            f.runtime
                .check(
                    CheckArgs {
                        expect: None,
                        reference: None,
                        document_id: Some(doc.document_id),
                        edit_id: None,
                        expected_source_hash: doc.source_hash.clone(),
                        wait_ms: None,
                    },
                    false,
                )
                .unwrap(),
        );
    }
    until(|| f.engine.active.load(Ordering::SeqCst) == 2).await;
    assert_eq!(
        f.runtime.library.get_job(second.job_id).unwrap().state,
        JobState::Queued
    );
    assert_eq!(f.engine.peak.load(Ordering::SeqCst), 2);
    f.runtime.cancel(first.job_id).unwrap();
    f.runtime.cancel(first.job_id).unwrap();
    assert_eq!(
        wait_job(&f.runtime, first.job_id).await.state,
        JobState::Cancelled
    );
    f.engine.hold.store(false, Ordering::Release);
    for job in jobs.into_iter().skip(1) {
        let actual = wait_job(&f.runtime, job.job_id).await;
        assert_eq!(actual.state, JobState::Done, "{actual:?}");
    }
    until(|| f.engine.active.load(Ordering::SeqCst) == 0).await;
    assert_eq!(
        f.runtime.library.get_job(first.job_id).unwrap().state,
        JobState::Cancelled
    );
    f.finish().await;
}

#[tokio::test]
async fn invalid_wait_is_rejected_before_queueing() {
    let f = Fixture::new(false).await;
    let before = f.runtime.library.list_jobs().unwrap().len();
    let error = f
        .runtime
        .check(
            CheckArgs {
                expect: None,
                reference: None,
                document_id: Some(f.doc.document_id),
                edit_id: None,
                expected_source_hash: f.doc.source_hash.clone(),
                wait_ms: Some(30_001),
            },
            false,
        )
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidRequest);
    assert_eq!(f.runtime.library.list_jobs().unwrap().len(), before);
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn running_import_restore_output_cancellation_finishes_before_publishing() {
    let f = Fixture::new(true).await;
    f.engine.hold.store(true, Ordering::Release);
    let imported = f
        .runtime
        .import(
            ImportArgs {
                musicxml_converter: None,
                midi_notation: None,
                audio_options: None,
                model_service: None,
                title: Some("cancel import".into()),
                format: Some(InputFormat::Ly),
                path: String::new(),
                confirmation: None,
                author: Some("test".into()),
                expect: None,
                reference: None,
                wait_ms: None,
            },
            SOURCE.to_vec(),
        )
        .unwrap();
    until(|| f.engine.active.load(Ordering::SeqCst) == 1).await;
    let progress = f
        .runtime
        .job_outcome(JobArgs {
            detail: DetailLevel::Summary,
            job_id: imported.job_id,
            action: JobAction::Get,
            wait_ms: None,
            section: None,
            offset: 0,
            limit: None,
            measure_range: None,
            voice: None,
            track: None,
            channel: None,
        })
        .unwrap()
        .progress
        .unwrap();
    assert_eq!(progress.phase, "rendering-score");
    assert!(progress.elapsed_ms.is_some());
    f.runtime.cancel(imported.job_id).unwrap();
    assert_eq!(
        wait_job(&f.runtime, imported.job_id).await.state,
        JobState::Cancelled
    );
    until(|| f.engine.active.load(Ordering::SeqCst) == 0).await;
    assert_eq!(f.runtime.library.list_documents().unwrap().len(), 1);
    let restored = f
        .runtime
        .restore(RestoreArgs {
            version_id: f.doc.head_version_id.unwrap(),
            base_version_id: f.doc.head_version_id.unwrap(),
            expected_source_hash: f.doc.source_hash.clone(),
            discard_current_edit: false,
            author: Some("test".into()),
            summary: "cancel restore".into(),
            wait_ms: None,
        })
        .unwrap();
    until(|| f.engine.active.load(Ordering::SeqCst) == 1).await;
    f.runtime.cancel(restored.job_id).unwrap();
    assert_eq!(
        wait_job(&f.runtime, restored.job_id).await.state,
        JobState::Cancelled
    );
    until(|| f.engine.active.load(Ordering::SeqCst) == 0).await;
    assert_eq!(
        f.runtime.library.history(f.doc.document_id).unwrap().len(),
        1
    );
    let path = f.root.path().join("cancelled.pdf");
    let exported = f
        .runtime
        .output(OutputArgs {
            source: OutputSource::Version {
                version_id: f.doc.head_version_id.unwrap(),
            },
            format: OutputFormat::Pdf,
            pages: None,
            width: None,
            pdf_password: None,
            pdf_outline: None,
            png_quality: None,
            png_transparent: None,
            output_path: Some(path.to_string_lossy().into_owned()),
            output_directory: None,
            crop: None,
            padding_staff_spaces: None,
            expand_repeats: None,
            omit_unpaired_slurs: None,
            reverb: None,
            audio_range: None,
            include_annotations: None,
            include_history: None,
            include_drawing: None,
            wait_ms: None,
        })
        .unwrap();
    until(|| f.engine.active.load(Ordering::SeqCst) == 1).await;
    f.runtime.stop().unwrap();
    assert_eq!(
        wait_job(&f.runtime, exported.job_id).await.state,
        JobState::Cancelled
    );
    assert!(!path.exists());
    f.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn output_progress_is_live_and_cleared_after_cancellation() {
    let mut f = Fixture::new(false).await;
    f.engine.hold.store(true, Ordering::Release);
    let job = f
        .runtime
        .output(OutputArgs {
            source: OutputSource::Version {
                version_id: f.doc.head_version_id.unwrap(),
            },
            format: OutputFormat::MusicXml,
            pages: None,
            width: None,
            pdf_password: None,
            pdf_outline: None,
            png_quality: None,
            png_transparent: None,
            include_annotations: None,
            include_history: None,
            include_drawing: None,
            output_path: None,
            output_directory: None,
            crop: None,
            padding_staff_spaces: None,
            expand_repeats: None,
            omit_unpaired_slurs: None,
            reverb: None,
            audio_range: None,
            wait_ms: None,
        })
        .unwrap();
    let args = JobArgs {
        detail: DetailLevel::Summary,
        job_id: job.job_id,
        action: JobAction::Get,
        wait_ms: None,
        section: None,
        offset: 0,
        limit: None,
        measure_range: None,
        voice: None,
        track: None,
        channel: None,
    };
    assert!(
        f.runtime
            .job_outcome(args.clone())
            .unwrap()
            .progress
            .is_none()
    );
    f.scheduler = Some(tokio::spawn(f.runtime.clone().schedule()));
    until(|| {
        f.runtime
            .job_outcome(args.clone())
            .unwrap()
            .progress
            .as_ref()
            .is_some_and(|progress| progress.phase == "generating")
    })
    .await;
    let progress = f
        .runtime
        .job_outcome(args.clone())
        .unwrap()
        .progress
        .unwrap();
    assert_eq!((progress.completed, progress.total), (None, None));
    f.runtime.cancel(job.job_id).unwrap();
    assert_eq!(
        wait_job(&f.runtime, job.job_id).await.state,
        JobState::Cancelled
    );
    assert!(f.runtime.job_outcome(args).unwrap().progress.is_none());
    f.finish().await;
}
