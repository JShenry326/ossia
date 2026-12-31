use super::*;

#[test]
fn ownership_unchanged_commits_and_explicit_workspace_adoption() {
    let f = Fixture::new();
    let edit = f.begin();
    assert_eq!(
        f.library
            .begin_edit(BeginEditRequest {
                document_id: f.doc.document_id,
                base_version_id: f.doc.head_version_id,
                expected_source_hash: &f.doc.source_hash,
                author: "other",
                target_measures: None,
                adopt_workspace: false
            })
            .unwrap_err()
            .code,
        ErrorCode::EditBusy
    );
    assert!(
        !serde_json::to_string(&f.library.get_document(f.doc.document_id).unwrap())
            .unwrap()
            .contains(&edit.edit_id.to_string())
    );
    let version = f.commit(&edit, &f.doc.source_hash).unwrap();
    assert_eq!(Some(version.version_id), f.doc.head_version_id);
    assert_eq!(f.library.history(f.doc.document_id).unwrap().len(), 1);
    assert_eq!(
        f.commit(&edit, &f.doc.source_hash).unwrap_err().code,
        ErrorCode::Conflict
    );
    let hash = f.write("unknown");
    assert_eq!(
        f.library
            .begin_edit(BeginEditRequest {
                document_id: f.doc.document_id,
                base_version_id: f.doc.head_version_id,
                expected_source_hash: &hash,
                author: "agent",
                target_measures: None,
                adopt_workspace: false
            })
            .unwrap_err()
            .code,
        ErrorCode::DirtyWorkspace
    );
    let edit = f
        .library
        .begin_edit(BeginEditRequest {
            document_id: f.doc.document_id,
            base_version_id: f.doc.head_version_id,
            expected_source_hash: &hash,
            author: "agent",
            target_measures: None,
            adopt_workspace: true,
        })
        .unwrap();
    f.library.end_edit(edit.edit_id).unwrap();
    assert_eq!(fs::read(&f.doc.source_path).unwrap(), b"unknown");
    assert!(f.library.get_document(f.doc.document_id).unwrap().dirty);
    assert_eq!(
        f.library
            .discard(
                f.doc.document_id,
                None,
                f.doc.head_version_id,
                &f.doc.source_hash
            )
            .unwrap_err()
            .code,
        ErrorCode::Conflict
    );
    f.library
        .discard(f.doc.document_id, None, f.doc.head_version_id, &hash)
        .unwrap();
    assert_eq!(fs::read(&f.doc.source_path).unwrap(), b"A c'1");
}

#[test]
fn commit_requires_exact_checked_source_head_and_undamaged_svg() {
    let f = Fixture::new();
    let edit = f.begin();
    let hash = f.write("B");
    assert_eq!(
        f.commit(&edit, &hash).unwrap_err().code,
        ErrorCode::CompileFailed
    );
    let result = f.check(&edit, &hash);
    assert_eq!(result.job.state, JobState::Done);
    let changed = f.write("C");
    assert_eq!(
        f.commit(&edit, &hash).unwrap_err().code,
        ErrorCode::Conflict
    );
    assert_eq!(
        f.commit(&edit, &changed).unwrap_err().code,
        ErrorCode::CompileFailed
    );
    f.write("B");
    assert_eq!(
        f.library
            .commit(CommitRequest {
                edit_id: edit.edit_id,
                base_version_id: None,
                expected_source_hash: &hash,
                summary: "stale"
            })
            .unwrap_err()
            .code,
        ErrorCode::Conflict
    );
    let asset = f
        .library
        .artifact_root()
        .unwrap()
        .join(&result.render.pages[0].artifact.path);
    fs::write(asset, b"damaged").unwrap();
    assert_eq!(
        f.commit(&edit, &hash).unwrap_err().code,
        ErrorCode::StorageError
    );
    assert_eq!(f.library.history(f.doc.document_id).unwrap().len(), 1);
}

#[test]
fn failed_svg_and_partial_formats_have_independent_commit_gates() {
    let f = Fixture::new();
    let edit = f.begin();
    let hash = f.write("BROKEN");
    assert_eq!(f.check(&edit, &hash).job.state, JobState::Error);
    assert_eq!(
        f.commit(&edit, &hash).unwrap_err().code,
        ErrorCode::CompileFailed
    );
    let hash = f.write("valid NO_MIDI opaque Scheme");
    let options = CompileOptions {
        formats: vec![RenderFormat::Svg, RenderFormat::Midi],
        point_and_click: true,
    };
    let result = f
        .library
        .check(
            &f.engine,
            CheckRequest {
                expect: None,
                reference: None,
                document_id: f.doc.document_id,
                edit_id: Some(edit.edit_id),
                expected_source_hash: &hash,
                options: &options,
            },
            &RunContext::default(),
        )
        .unwrap();
    assert_eq!(result.job.state, JobState::Done);
    assert_eq!(result.render.format_errors[0].format, RenderFormat::Midi);
    f.commit(&edit, &hash).unwrap();
    assert!(!f.library.get_document(f.doc.document_id).unwrap().dirty);
}

#[test]
fn source_replacement_missing_file_and_symlink_escape_are_detected() {
    let f = Fixture::source("\u{feff}中文😀\r\nA\r\n");
    let bytes = fs::read(&f.doc.source_path).unwrap();
    assert_eq!(bytes, "\u{feff}中文😀\r\nA\r\n".as_bytes());
    let path = Path::new(&f.doc.source_path);
    fs::remove_file(path).unwrap();
    assert_eq!(
        f.library
            .observe_source(f.doc.document_id)
            .unwrap_err()
            .code,
        ErrorCode::NotFound
    );
    fs::write(path, &bytes).unwrap();
    assert!(!f.library.observe_source(f.doc.document_id).unwrap().dirty);
    #[cfg(unix)]
    {
        fs::remove_file(path).unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside.path(), b"external").unwrap();
        std::os::unix::fs::symlink(outside.path(), path).unwrap();
        assert_eq!(
            f.library
                .observe_source(f.doc.document_id)
                .unwrap_err()
                .code,
            ErrorCode::StorageError
        );
        assert_eq!(fs::read(outside.path()).unwrap(), b"external");
    }
}

#[test]
fn title_update_preserves_source_history_and_rejects_invalid_values() {
    let f = Fixture::source("A c'1");
    let before = f.library.get_document(f.doc.document_id).unwrap();
    let history = f.library.history(f.doc.document_id).unwrap();

    let updated = f
        .library
        .update_title(f.doc.document_id, "  New title  ")
        .unwrap();
    assert_eq!(updated.title, "New title");
    assert_eq!(updated.source_hash, before.source_hash);
    assert_eq!(updated.head_version_id, before.head_version_id);
    assert_eq!(updated.dirty, before.dirty);
    assert_eq!(updated.edit_state, before.edit_state);
    assert!(!updated.updated_at.is_empty());
    assert_eq!(
        f.library.get_document(f.doc.document_id).unwrap().title,
        "New title"
    );
    assert_eq!(f.library.list_documents().unwrap()[0].title, "New title");
    assert_eq!(fs::read(&f.doc.source_path).unwrap(), b"A c'1");
    assert_eq!(f.library.history(f.doc.document_id).unwrap(), history);

    let too_long = "x".repeat(201);
    for title in [" ", "a\nb", too_long.as_str()] {
        assert_eq!(
            f.library
                .update_title(f.doc.document_id, title)
                .unwrap_err()
                .code,
            ErrorCode::InvalidInput
        );
    }

    let current = f.library.get_document(f.doc.document_id).unwrap();
    f.library
        .trash(f.doc.document_id, &current.source_hash)
        .unwrap();
    assert_eq!(
        f.library
            .update_title(f.doc.document_id, "trashed")
            .unwrap_err()
            .code,
        ErrorCode::NotFound
    );
}
