use super::*;

#[test]
fn delete_versions_preserves_ancestry_and_rejects_invalid_batches() {
    let f = Fixture::new();
    let a = f.doc.head_version_id.unwrap();
    let b = f.change("B");
    let c = f.change("C");
    let d = f.change("D");
    let e = f.change("E");
    let doc = f.doc.document_id;

    assert_eq!(
        f.library
            .delete_versions(doc, &[b.version_id, e.version_id])
            .unwrap_err()
            .code,
        ErrorCode::Conflict
    );
    assert_eq!(f.library.history(doc).unwrap().len(), 5);
    assert!(
        f.library
            .delete_versions(doc, &[b.version_id, VersionId::new()])
            .is_err()
    );
    assert_eq!(f.library.history(doc).unwrap().len(), 5);

    f.library
        .delete_versions(
            doc,
            &[b.version_id, c.version_id, e.parent_version_id.unwrap()],
        )
        .unwrap();
    let history = f.library.history(doc).unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].version_id, a);
    assert_eq!(history[1].version_id, e.version_id);
    assert_eq!(history[1].parent_version_id, Some(a));
    assert_eq!(history[1].seq, 5);
    assert!(f.library.version_snapshot(d.version_id).is_err());
    let next = f.change("F");
    assert_eq!(next.seq, 6);
    assert_eq!(next.parent_version_id, Some(e.version_id));
    assert_eq!(f.restore(a).unwrap().seq, 7);
}

#[test]
fn delete_nonconsecutive_versions_preserves_shared_snapshots() {
    let f = Fixture::new();
    let a = f.doc.head_version_id.unwrap();
    let b = f.change("B");
    let c = f.restore(a).unwrap();
    let d = f.change("D");
    let e = f.restore(a).unwrap();

    f.library
        .delete_versions(f.doc.document_id, &[b.version_id, d.version_id])
        .unwrap();
    let history = f.library.history(f.doc.document_id).unwrap();
    assert_eq!(
        history.iter().map(|v| v.seq).collect::<Vec<_>>(),
        vec![1, 3, 5]
    );
    assert_eq!(history[1].parent_version_id, Some(a));
    assert_eq!(history[2].parent_version_id, Some(c.version_id));
    assert_eq!(
        f.library.version_snapshot(e.version_id).unwrap().bytes(),
        b"A c'1"
    );
    assert_eq!(f.restore(c.version_id).unwrap().seq, 6);
}

#[test]
fn restore_appends_distinct_nodes_even_when_content_repeats() {
    let f = Fixture::new();
    let a = f.doc.head_version_id.unwrap();
    let b = f.change("B");
    let restored = f.restore(a).unwrap();
    assert_eq!(restored.parent_version_id, Some(b.version_id));
    assert_eq!(restored.seq, 3);
    assert_eq!(restored.origin, VersionOrigin::Restore);
    assert_eq!(restored.source_hash, f.doc.source_hash);
    assert_ne!(restored.version_id, a);
    let c = f.change("C");
    assert_eq!((c.seq, c.parent_version_id), (4, Some(restored.version_id)));
    let same = f.restore(c.version_id).unwrap();
    assert_eq!(same.seq, 5);
    assert_ne!(same.version_id, c.version_id);
    assert_eq!(same.parent_version_id, Some(c.version_id));
    assert_eq!(fs::read(&f.doc.source_path).unwrap(), b"C");
    assert_eq!(f.library.version_snapshot(a).unwrap().bytes(), b"A c'1");
}

#[test]
fn dirty_restore_and_wrong_discard_capability_never_overwrite_files() {
    let f = Fixture::new();
    let target = f.doc.head_version_id.unwrap();
    let edit = f.begin();
    let hash = f.write("B");
    assert_eq!(f.restore(target).unwrap_err().code, ErrorCode::EditBusy);
    assert_eq!(
        f.library
            .discard(f.doc.document_id, None, f.doc.head_version_id, &hash)
            .unwrap_err()
            .code,
        ErrorCode::EditBusy
    );
    assert_eq!(
        f.library
            .discard(
                f.doc.document_id,
                Some(EditId::new()),
                f.doc.head_version_id,
                &hash
            )
            .unwrap_err()
            .code,
        ErrorCode::EditBusy
    );
    f.library.end_edit(edit.edit_id).unwrap();
    assert_eq!(
        f.restore(target).unwrap_err().code,
        ErrorCode::DirtyWorkspace
    );
    assert_eq!(fs::read(&f.doc.source_path).unwrap(), b"B");
}

#[test]
fn explicit_restore_discards_draft_and_ends_edit() {
    let f = Fixture::new();
    let target = f.doc.head_version_id.unwrap();
    let edit = f.begin();
    let hash = f.write("unfinished draft");
    let restored = f
        .library
        .restore(
            &f.engine,
            RestoreRequest {
                target_version_id: target,
                base_version_id: Some(target),
                expected_source_hash: &hash,
                discard_current_edit: true,
                author: "user",
                summary: "restore",
            },
            &RunContext::default(),
        )
        .unwrap();
    assert_eq!(fs::read(&f.doc.source_path).unwrap(), b"A c'1");
    assert_eq!(restored.origin, VersionOrigin::Restore);
    assert_eq!(
        f.library.get_edit(edit.edit_id).unwrap().status,
        EditStatus::Ended
    );
    assert!(!f.library.get_document(f.doc.document_id).unwrap().dirty);
}

#[test]
fn explicit_restore_preserves_edit_on_compile_failure_or_concurrent_write() {
    let f = Fixture::new();
    let target = f.doc.head_version_id.unwrap();
    let edit = f.begin();
    let hash = f.write("draft");
    let request = || RestoreRequest {
        target_version_id: target,
        base_version_id: Some(target),
        expected_source_hash: &hash,
        discard_current_edit: true,
        author: "user",
        summary: "restore",
    };
    *f.engine.error.lock().unwrap() = Some(AppError::new(ErrorCode::CompileFailed, "failed"));
    assert!(
        f.library
            .restore(&f.engine, request(), &RunContext::default())
            .is_err()
    );
    assert_eq!(fs::read(&f.doc.source_path).unwrap(), b"draft");
    assert_eq!(
        f.library.get_edit(edit.edit_id).unwrap().status,
        EditStatus::Active
    );
    let path = f.doc.source_path.clone();
    *f.engine.hook.lock().unwrap() =
        Some(Box::new(move |_| fs::write(&path, "newer draft").unwrap()));
    assert!(
        f.library
            .restore(&f.engine, request(), &RunContext::default())
            .is_err()
    );
    assert_eq!(fs::read(&f.doc.source_path).unwrap(), b"newer draft");
    assert_eq!(
        f.library.get_edit(edit.edit_id).unwrap().status,
        EditStatus::Active
    );
}

#[test]
fn explicit_restore_ends_unchanged_edit_and_discards_unowned_draft() {
    let f = Fixture::new();
    let target = f.doc.head_version_id.unwrap();
    let edit = f.begin();
    let restore = |base, hash: &ContentHash| {
        f.library
            .restore(
                &f.engine,
                RestoreRequest {
                    target_version_id: target,
                    base_version_id: Some(base),
                    expected_source_hash: hash,
                    discard_current_edit: true,
                    author: "user",
                    summary: "restore",
                },
                &RunContext::default(),
            )
            .unwrap()
    };
    let first = restore(target, &f.doc.source_hash);
    assert_eq!(
        f.library.get_edit(edit.edit_id).unwrap().status,
        EditStatus::Ended
    );
    let draft = f.write("unowned draft");
    let second = restore(first.version_id, &draft);
    assert_eq!(second.parent_version_id, Some(first.version_id));
    assert_eq!(fs::read(&f.doc.source_path).unwrap(), b"A c'1");
}
