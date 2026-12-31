use super::*;

#[test]
fn queued_history_is_pinned_while_the_editor_continues_writing() {
    let f = crate::test_support::Fixture::new();
    let id = f.doc.document_id;
    let snapshot = f.library.source_snapshot(id).unwrap();
    let args = serde_json::from_value(serde_json::json!({
        "source":{"kind":"draft","documentId":id},
        "format":"ossia","includeHistory":true,
    }))
    .unwrap();
    let pending = f.library.prepare_score_package(&snapshot, &args).unwrap();
    let cancelled = f.library.prepare_score_package(&snapshot, &args).unwrap();
    f.change("private later edit");
    let context = RunContext::default();
    let package = f.library.collect_score_package(pending, &context).unwrap();
    assert_eq!(package.versions.len(), 1);
    assert_eq!(package.versions[0].source_hash, *snapshot.source_hash());
    let progress = context.progress().unwrap();
    assert_eq!(progress.phase, "preparing");
    assert_eq!(progress.completed, Some(1));
    assert_eq!(progress.total, Some(1));
    context.cancellation.cancel();
    assert_eq!(
        f.library
            .collect_score_package(cancelled, &context)
            .err()
            .unwrap()
            .code,
        ErrorCode::Cancelled
    );
}
