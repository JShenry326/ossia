use super::*;
use crate::test_support::Fixture;
use std::io::Write;

impl Library {
    fn score_package(&self, snapshot: &SourceSnapshot, args: &OutputArgs) -> Result<ScorePackage> {
        let capture = self.prepare_score_package(snapshot, args)?;
        self.collect_score_package(capture, &RunContext::default())
    }
}

fn export(f: &Fixture) -> File {
    let mut file = tempfile::tempfile().unwrap();
    f.library
        .export_score_copy(f.doc.document_id, &mut file, &RunContext::default())
        .unwrap();
    file
}

#[test]
fn copies_gaps_repeated_content_dirty_workspace_and_attachments_independently() {
    let f = Fixture::new();
    let id = f.doc.document_id;
    let removed = f.change("B d'1");
    f.change("C e'1");
    f.restore(f.doc.head_version_id.unwrap()).unwrap();
    f.library
        .delete_versions(id, &[removed.version_id])
        .unwrap();
    f.begin();
    let workspace = f.write("invalid draft {");
    let drawing = f
        .library
        .save_drawing(
            id,
            Drawing {
                revision: 0,
                strokes: vec![DrawingStroke {
                    page: 1,
                    width: 0.01,
                    color: DrawingColor::Red,
                    points: vec![DrawingPoint { x: 0.1, y: 0.2 }],
                }],
            },
        )
        .unwrap();
    let settings = f
        .library
        .save_score_settings(id, ScoreSettings::default())
        .unwrap();
    let mut file = export(&f);
    f.write("changed after drag");
    let target = Fixture::new();
    let library = &target.library;
    for n in 2..=3 {
        let copy = library
            .import_score_copy(&mut file, &RunContext::default(), |_| Ok(()), || Ok(()))
            .unwrap();
        assert_ne!(id, copy.document_id);
        assert_eq!(copy.title, format!("合成谱 ({n})"));
        let doc = library.get_document(copy.document_id).unwrap();
        assert!(doc.dirty);
        assert_eq!(doc.edit_state, DocumentEditState::Idle);
        assert_eq!(doc.source_hash, workspace);
        let versions = library.history(copy.document_id).unwrap();
        assert_eq!(
            versions.iter().map(|v| v.seq).collect::<Vec<_>>(),
            [1, 3, 4]
        );
        assert_eq!(doc.head_version_id, Some(versions[2].version_id));
        let mut previous = None;
        for (v, original) in versions.iter().zip(f.library.history(id).unwrap()) {
            assert_ne!(v.version_id, original.version_id);
            assert_eq!(v.parent_version_id, previous);
            previous = Some(v.version_id);
            assert_eq!(v.source_hash, original.source_hash);
            assert_eq!(v.created_at, original.created_at);
            assert_eq!(v.origin, original.origin);
            assert_eq!(v.author, original.author);
            assert_eq!(v.summary, original.summary);
        }
        assert_eq!(library.drawing(doc.document_id).unwrap(), drawing);
        assert_eq!(library.score_settings(doc.document_id).unwrap(), settings);
        assert_eq!(
            fs::read(
                Path::new(&doc.source_path)
                    .parent()
                    .unwrap()
                    .join("original/input.ly")
            )
            .unwrap(),
            b"invalid draft {"
        );
        fs::write(doc.source_path, "new target").unwrap();
        assert_eq!(
            f.library.source_snapshot(id).unwrap().source(),
            "changed after drag"
        );
    }
}

#[test]
fn separate_drags_create_independent_copies_of_the_same_package() {
    let source = Fixture::new();
    let target = Fixture::new();
    let mut file = export(&source);
    let mut drop_score = || {
        target
            .library
            .import_score_copy(&mut file, &RunContext::default(), |_| Ok(()), || Ok(()))
            .unwrap()
    };
    let first = drop_score();
    let second = drop_score();
    assert!(!first.existing && !second.existing);
    assert_ne!(first.document_id, second.document_id);
    assert_eq!(first.workspace_hash, second.workspace_hash);
    let a = target.library.get_document(first.document_id).unwrap();
    let b = target.library.get_document(second.document_id).unwrap();
    assert_ne!(a.head_version_id, b.head_version_id);
    fs::write(a.source_path, "edit first copy").unwrap();
    assert_eq!(
        target
            .library
            .source_snapshot(b.document_id)
            .unwrap()
            .source_hash(),
        &second.workspace_hash
    );
}

#[test]
fn corrupt_or_cancelled_snapshot_never_publishes() {
    let f = Fixture::new();
    let target = Fixture::new();
    let mut file = export(&f);
    let run = RunContext::default();
    let result = target.library.import_score_copy(
        &mut file,
        &run,
        |_| {
            run.cancellation.cancel();
            Ok(())
        },
        || panic!("cancelled while restoring history"),
    );
    assert!(matches!(result, Err(e) if e.code == ErrorCode::Cancelled));
    assert!(
        target
            .library
            .import_score_copy(
                &mut file,
                &RunContext::default(),
                |_| Ok(()),
                || Err(conflict("cancel"))
            )
            .is_err()
    );
    file.rewind().unwrap();
    file.write_all(b"bad").unwrap();
    assert!(
        target
            .library
            .import_score_copy(&mut file, &RunContext::default(), |_| Ok(()), || Ok(()))
            .is_err()
    );
    assert_eq!(
        target
            .library
            .management_score_page(false, 20, 0)
            .unwrap()
            .total,
        1
    );
}

#[test]
fn omits_deleted_initial_source() {
    let f = Fixture::new();
    f.change("B d'1");
    f.library
        .delete_versions(f.doc.document_id, &[f.doc.head_version_id.unwrap()])
        .unwrap();
    let target = Fixture::source("C f'1");
    let copy = target
        .library
        .import_score_copy(
            &mut export(&f),
            &RunContext::default(),
            |_| Ok(()),
            || Ok(()),
        )
        .unwrap();
    assert_eq!(target.library.history(copy.document_id).unwrap()[0].seq, 2);
    assert!(
        !target
            .library
            .has_initial_content(&f.doc.source_hash)
            .unwrap()
    );
    assert!(!target.library.get_document(copy.document_id).unwrap().dirty);
}

#[test]
fn recovery_preserves_published_scores_and_unrelated_imports() {
    let f = Fixture::new();
    let lib = &f.library;
    let dir = lib.store.path(STAGING).unwrap();
    let pending = DocumentId::new();
    let partial = lib.store.path(&format!("documents/{pending}")).unwrap();
    let unrelated = lib.store.path("imports/copy-elsewhere").unwrap();
    for path in [&dir.join("copy-partial"), &partial, &unrelated] {
        fs::create_dir_all(path).unwrap();
    }
    for id in [pending, f.doc.document_id] {
        fs::write(dir.join(format!("publishing-{id}")), b"").unwrap();
    }
    lib.recover_score_copies().unwrap();
    assert!(!partial.exists());
    assert!(unrelated.exists());
    assert!(lib.source_snapshot(f.doc.document_id).is_ok());
    assert_eq!(fs::read_dir(dir).unwrap().count(), 0);
}

fn round_trip(package: &ScorePackage) -> ScorePackage {
    let mut stream = std::io::Cursor::new(Vec::new());
    package.write(&mut stream).unwrap();
    ScorePackage::read(stream).unwrap()
}

fn import(target: &Fixture, package: &ScorePackage) -> CopiedScore {
    target
        .library
        .import_score_package(round_trip(package), true, |_| Ok(()), || Ok(()))
        .unwrap()
}

#[test]
fn failed_check_keeps_draft_and_current_workspace_controls_deduplication() {
    let target = Fixture::new();
    let package = ScorePackage::basic(
        b"BROKEN {".to_vec(),
        "草稿".into(),
        "Draft".into(),
        BTreeMap::new(),
    )
    .unwrap();
    let copy = import(&target, &package);
    assert!(!copy.existing);
    let id = copy.document_id;
    let _ = target.library.check(
        &target.engine,
        CheckRequest {
            expect: None,
            reference: None,
            document_id: id,
            edit_id: None,
            expected_source_hash: package.source_hash(),
            options: &CompileOptions::default(),
        },
        &RunContext::default(),
    );
    let doc = target.library.get_document(id).unwrap();
    assert!(doc.dirty);
    assert!(doc.head_version_id.is_none());
    assert!(doc.last_successful_render.is_none());
    assert_eq!(
        target.library.source_snapshot(id).unwrap().bytes(),
        package.source()
    );
    assert_eq!(import(&target, &package).document_id, id);
    fs::write(&doc.source_path, "edited").unwrap();
    let other = import(&target, &package);
    assert_ne!(id, other.document_id);
    assert!(!other.existing);
    assert_eq!(
        target.library.source_snapshot(id).unwrap().source(),
        "edited"
    );
}

fn mark_version(f: &Fixture, version: &Version) {
    let id = f.doc.document_id;
    let key = f
        .library
        .render_version(&f.engine, id, version.version_id, &RunContext::default())
        .unwrap()
        .render_key;
    let annotations = vec![SelectionAnnotation {
        id: "pin".into(),
        text: format!("revision {}", version.seq),
        targets: vec![SelectionTarget::Element {
            element_id: "target".into(),
        }],
        boxes: vec![],
    }];
    let drawing = Drawing {
        revision: 1,
        strokes: vec![DrawingStroke {
            page: version.seq as u32,
            width: 0.005,
            color: DrawingColor::Red,
            points: vec![DrawingPoint { x: 0.9, y: 0.1 }],
        }],
    };
    f.library
        .save_score_memory(
            id,
            &format!("{key}:{}", version.version_id),
            &serde_json::json!({"annotations":annotations,"drawing":drawing}),
            false,
        )
        .unwrap();
}

#[test]
fn all_attachment_combinations_stop_at_selection_and_round_trip_scoped_marks() {
    let f = Fixture::new();
    f.change("second");
    let selected = f.restore(f.doc.head_version_id.unwrap()).unwrap();
    let future = f.change("private later version");
    for version in f.library.history(f.doc.document_id).unwrap() {
        mark_version(&f, &version);
    }
    let snap = f.library.version_snapshot(selected.version_id).unwrap();
    for bits in 0..8 {
        let target = Fixture::source("unrelated");
        let annotations = bits & 1 != 0;
        let drawing = bits & 2 != 0;
        let history = bits & 4 != 0;
        let args: OutputArgs = serde_json::from_value(serde_json::json!({
            "source":{"kind":"version","versionId":selected.version_id},"format":"ossia",
            "includeAnnotations":annotations,"includeDrawing":drawing,"includeHistory":history
        }))
        .unwrap();
        let package = f.library.score_package(&snap, &args).unwrap();
        assert_eq!(package.is_basic(), bits == 0);
        assert_eq!(package.source(), snap.bytes());
        let copy = import(&target, &package);
        let id = copy.document_id;
        if annotations {
            assert_eq!(copy.annotations[0].text, "revision 3");
        } else {
            assert!(copy.annotations.is_empty());
        }
        let ink = target.library.drawing(id).unwrap();
        if drawing {
            assert_eq!(ink.strokes[0].page, 3);
        } else {
            assert!(ink.strokes.is_empty());
        }
        let versions = target.library.history(id).unwrap();
        assert_eq!(versions.len(), if history { 3 } else { 0 });
        assert!(target.library.store.get(&future.source_hash).is_err());
        for version in versions {
            let key = target
                .library
                .render_version(
                    &target.engine,
                    id,
                    version.version_id,
                    &RunContext::default(),
                )
                .unwrap()
                .render_key;
            let data = target
                .library
                .score_memory(
                    id,
                    &format!("{key}:{}", version.version_id),
                    &["annotations"],
                )
                .unwrap();
            if annotations {
                assert_eq!(
                    data["annotations"][0]["text"],
                    format!("revision {}", version.seq)
                );
            } else {
                assert!(data["annotations"].is_null());
            }
            let ink = target
                .library
                .drawing_for_version(id, &key, version.version_id, None)
                .unwrap();
            if drawing {
                assert_eq!(ink.strokes[0].page, version.seq as u32);
            } else {
                assert!(ink.strokes.is_empty());
            }
        }
        let same = import(&target, &package);
        assert!(same.existing, "bits={bits}");
        assert_eq!(same.document_id, id);
        if drawing {
            target
                .library
                .save_drawing(
                    id,
                    Drawing {
                        revision: 1,
                        strokes: vec![],
                    },
                )
                .unwrap();
            let other = import(&target, &package);
            assert!(!other.existing);
            assert_ne!(other.document_id, id);
        }
    }
}

#[test]
fn draft_without_saved_history_matches_after_first_successful_check() {
    let source = Fixture::new();
    let target = Fixture::new();
    let basic = ScorePackage::basic(
        b"first save".to_vec(),
        "草稿".into(),
        "Draft".into(),
        BTreeMap::new(),
    )
    .unwrap();
    let id = import(&source, &basic).document_id;
    let args: OutputArgs = serde_json::from_value(serde_json::json!({
        "source":{"kind":"draft","documentId":id},"format":"ossia","includeHistory":true
    }))
    .unwrap();
    let snapshot = source.library.source_snapshot(id).unwrap();
    let package = source.library.score_package(&snapshot, &args).unwrap();
    assert!(package.is_basic());
    let copy = import(&target, &package);
    let id = copy.document_id;
    target
        .library
        .check(
            &target.engine,
            CheckRequest {
                expect: None,
                reference: None,
                document_id: id,
                edit_id: None,
                expected_source_hash: package.source_hash(),
                options: &CompileOptions::default(),
            },
            &RunContext::default(),
        )
        .unwrap();
    target
        .library
        .finish_score_package(id, package.source_hash())
        .unwrap();
    assert_eq!(target.library.history(id).unwrap().len(), 1);
    let second = import(&target, &package);
    assert!(second.existing);
    assert_eq!(second.document_id, id);
}

#[test]
fn editing_imported_workspace_updates_head_without_changing_earlier_identical_source() {
    let source = Fixture::new();
    source.change("second");
    let head = source.restore(source.doc.head_version_id.unwrap()).unwrap();
    for version in source.library.history(source.doc.document_id).unwrap() {
        mark_version(&source, &version);
    }
    let export_head = |lib: &Library, version_id: VersionId| {
        let snapshot = lib.version_snapshot(version_id).unwrap();
        let args = serde_json::from_value(serde_json::json!({
            "source":{"kind":"version","versionId":version_id},"format":"ossia",
            "includeAnnotations":true,"includeDrawing":true,"includeHistory":true
        }))
        .unwrap();
        lib.score_package(&snapshot, &args).unwrap()
    };
    let original = export_head(&source.library, head.version_id);
    let target = Fixture::source("another");
    let lib = &target.library;
    let copy = import(&target, &original);
    let id = copy.document_id;
    let versions = lib.history(id).unwrap();
    let latest = versions.last().unwrap().version_id;
    let key = lib
        .render_version(&target.engine, id, latest, &RunContext::default())
        .unwrap()
        .render_key;
    let mut ink = lib.drawing(id).unwrap();
    assert!(
        lib.activate_score_memory(
            id,
            None,
            key.as_str(),
            ink.revision,
            ink.clone(),
            &serde_json::json!({})
        )
        .unwrap()
    );
    let mut notes = copy.annotations;
    notes[0].text = "updated".into();
    ink.strokes[0].page = 7;
    lib.save_drawing(id, ink).unwrap();
    lib.save_score_memory(
        id,
        key.as_str(),
        &serde_json::json!({"annotations":notes}),
        false,
    )
    .unwrap();
    let updated = export_head(lib, latest);
    let receiver = Fixture::source("other");
    let new_copy = import(&receiver, &updated);
    assert_eq!(new_copy.annotations, notes);
    assert_eq!(
        receiver
            .library
            .drawing(new_copy.document_id)
            .unwrap()
            .strokes[0]
            .page,
        7
    );
    let earlier = updated.entries.marks(&updated.manifest, Some(1)).unwrap();
    assert_eq!(earlier.notes.annotations[0].text, "revision 1");
    assert_eq!(earlier.strokes[0].page, 1);
    assert_eq!(lib.find_score_package(&updated).unwrap(), Some(id));
    assert_eq!(lib.find_score_package(&original).unwrap(), None);
    let mut cleared = lib.drawing(id).unwrap();
    cleared.strokes.clear();
    lib.drawing_for_render(id, &key, Some(cleared)).unwrap();
    lib.save_score_memory(
        id,
        key.as_str(),
        &serde_json::json!({"annotations":[]}),
        false,
    )
    .unwrap();
    let cleared = export_head(lib, latest);
    let marks = cleared.entries.marks(&cleared.manifest, None).unwrap();
    assert!(marks.notes.annotations.is_empty());
    assert!(marks.strokes.is_empty());
    assert_eq!(lib.find_score_package(&cleared).unwrap(), Some(id));
}

#[test]
fn drawing_before_first_render_does_not_replace_saved_ink_on_a_dirty_draft() {
    let source = Fixture::new();
    let target = Fixture::source("different");
    let lib = &target.library;
    let copy = lib
        .import_score_copy(
            &mut export(&source),
            &RunContext::default(),
            |_| Ok(()),
            || Ok(()),
        )
        .unwrap();
    let id = copy.document_id;
    let doc = lib.get_document(id).unwrap();
    fs::write(&doc.source_path, "unrendered new draft").unwrap();
    let mut ink = lib.drawing(id).unwrap();
    ink.strokes.push(DrawingStroke {
        page: 1,
        width: 0.01,
        color: DrawingColor::Red,
        points: vec![DrawingPoint { x: 0.4, y: 0.5 }],
    });
    lib.save_drawing(id, ink).unwrap();
    let saved = lib
        .version_ink(id, &doc.source_hash, doc.head_version_id.unwrap())
        .unwrap();
    assert!(saved.strokes.is_empty());
}

fn workspace_ink(f: &Fixture, version: VersionId) -> (ContentHash, Drawing) {
    let lib = &f.library;
    let id = f.doc.document_id;
    let key = lib
        .render_version(&f.engine, id, version, &RunContext::default())
        .unwrap()
        .render_key;
    let mut ink = lib.drawing(id).unwrap();
    assert!(
        lib.activate_score_memory(
            id,
            None,
            key.as_str(),
            ink.revision,
            ink.clone(),
            &serde_json::json!({})
        )
        .unwrap()
    );
    ink.strokes.push(DrawingStroke {
        page: 1,
        width: 0.01,
        color: DrawingColor::Red,
        points: vec![DrawingPoint { x: 0.1, y: 0.2 }],
    });
    (key, ink)
}

#[test]
fn restoring_identical_source_preserves_empty_marks() {
    let f = Fixture::new();
    let id = f.doc.document_id;
    let first = f.doc.head_version_id.unwrap();
    f.change("second");
    let head = f.restore(first).unwrap();
    let lib = &f.library;
    let (key, ink) = workspace_ink(&f, head.version_id);
    lib.save_drawing(id, ink).unwrap();
    let notes = serde_json::json!({"annotations":[{
        "id":"pin", "text":"only on the restored version",
        "targets":[{"kind":"element","elementId":"target"}], "boxes":[]
    }]});
    lib.save_score_memory(id, key.as_str(), &notes, false)
        .unwrap();
    let package = ScorePackage::read(export(&f)).unwrap();
    let root = package.entries.marks(&package.manifest, None).unwrap();
    assert_eq!(root.strokes.len(), 1);
    assert_eq!(root.notes.annotations.len(), 1);
    let earlier = package.entries.marks(&package.manifest, Some(1)).unwrap();
    assert!(earlier.strokes.is_empty());
    assert!(earlier.notes.annotations.is_empty());
    assert!(
        lib.drawing_for_version(id, &key, first, None)
            .unwrap()
            .strokes
            .is_empty()
    );
}

#[test]
fn delayed_clear_before_activation_updates_previous_version() {
    check_delayed_clear(true);
}

#[test]
fn delayed_clear_updates_archived_version_ink() {
    check_delayed_clear(false);
}

fn check_delayed_clear(before_activation: bool) {
    let f = Fixture::new();
    let id = f.doc.document_id;
    let first = f.doc.head_version_id.unwrap();
    let lib = &f.library;
    let (key, ink) = workspace_ink(&f, first);
    let mut saved = lib.drawing_for_render(id, &key, Some(ink)).unwrap();
    let second = f.change("second");
    let new_key = lib
        .render_version(&f.engine, id, second.version_id, &RunContext::default())
        .unwrap()
        .render_key;
    let activate = |drawing: &Drawing| {
        assert!(
            lib.activate_score_memory(
                id,
                Some(key.as_str()),
                new_key.as_str(),
                drawing.revision,
                drawing.clone(),
                &serde_json::json!({})
            )
            .unwrap()
        );
    };
    if !before_activation {
        activate(&saved);
    }
    let stale = saved.clone();
    saved.strokes.clear();
    let acknowledged = lib.drawing_for_render(id, &key, Some(saved)).unwrap();
    if before_activation {
        activate(&acknowledged);
    }
    assert!(acknowledged.strokes.is_empty());
    assert_eq!(
        lib.drawing_for_render(id, &key, Some(stale))
            .unwrap_err()
            .code,
        ErrorCode::Conflict
    );
    assert_eq!(
        lib.drawing_for_version(id, &key, first, None).unwrap(),
        acknowledged
    );
    assert_eq!(
        lib.drawing(id).unwrap().strokes.is_empty(),
        before_activation
    );
    let package = ScorePackage::read(export(&f)).unwrap();
    assert_eq!(
        package
            .entries
            .marks(&package.manifest, Some(1))
            .unwrap()
            .strokes
            .len(),
        0
    );
}

#[test]
fn clearing_legacy_shared_ink_preserves_the_earlier_revision() {
    let f = Fixture::new();
    let id = f.doc.document_id;
    let first = f.doc.head_version_id.unwrap();
    f.change("second");
    let head = f.restore(first).unwrap();
    let lib = &f.library;
    let (key, ink) = workspace_ink(&f, head.version_id);
    let mut saved = lib.save_drawing(id, ink).unwrap();
    // A pre-package library has live ink and an active render, but no
    // source mappings or version-specific records.
    lib.db()
        .unwrap()
        .execute(
            "DELETE FROM score_memory WHERE document_id=?1 AND kind!='active'",
            [id.to_string()],
        )
        .unwrap();
    saved.strokes.clear();
    lib.drawing_for_render(id, &key, Some(saved)).unwrap();
    let package = ScorePackage::read(export(&f)).unwrap();
    let earlier = package.entries.marks(&package.manifest, Some(1)).unwrap();
    assert_eq!(earlier.strokes.len(), 1);
    assert!(
        package
            .entries
            .marks(&package.manifest, None)
            .unwrap()
            .strokes
            .is_empty()
    );
}

#[test]
fn reactivated_render_rejects_stale_ink_after_archiving() {
    let f = Fixture::new();
    let id = f.doc.document_id;
    let first = f.doc.head_version_id.unwrap();
    let lib = &f.library;
    let second = f.change("second");
    let head = f.restore(first).unwrap();
    let (key, ink) = workspace_ink(&f, head.version_id);
    let saved = lib.drawing_for_render(id, &key, Some(ink)).unwrap();

    let new_key = lib
        .render_version(&f.engine, id, second.version_id, &RunContext::default())
        .unwrap()
        .render_key;
    let empty = Drawing {
        revision: 0,
        strokes: vec![],
    };
    let activate = |from: &ContentHash, to: &ContentHash, drawing: Drawing| {
        assert!(
            lib.activate_score_memory(
                id,
                Some(from.as_str()),
                to.as_str(),
                lib.drawing(id).unwrap().revision,
                drawing,
                &serde_json::json!({})
            )
            .unwrap()
        );
    };
    activate(&key, &new_key, empty.clone());

    activate(&new_key, &key, saved.clone());
    let latest = lib.drawing(id).unwrap();

    activate(&key, &new_key, empty);
    assert!(latest.revision > saved.revision);
    let mut stale = saved;
    stale.strokes.clear();
    let result = lib.drawing_for_render(id, &key, Some(stale));
    assert_eq!(result.unwrap_err().code, ErrorCode::Conflict);
    assert_eq!(lib.drawing_for_render(id, &key, None).unwrap(), latest);
    let mut clear = latest;
    clear.strokes.clear();
    let updated = lib.drawing_for_render(id, &key, Some(clear)).unwrap();
    assert_eq!(
        lib.drawing_for_version(id, &key, head.version_id, None)
            .unwrap(),
        updated
    );
}

#[test]
fn reactivation_preserves_independently_edited_version_ink() {
    let f = Fixture::new();
    let lib = &f.library;
    let id = f.doc.document_id;
    let first = f.doc.head_version_id.unwrap();
    let (key, ink) = workspace_ink(&f, first);
    let saved = lib.drawing_for_render(id, &key, Some(ink)).unwrap();
    let other = ContentHash::of(b"draft");
    let mut blank = saved.clone();
    blank.strokes.clear();
    assert!(
        lib.activate_score_memory(
            id,
            Some(key.as_str()),
            other.as_str(),
            saved.revision,
            blank.clone(),
            &serde_json::json!({})
        )
        .unwrap()
    );
    let independent = lib
        .drawing_for_version(id, &key, first, Some(blank))
        .unwrap();
    assert!(
        lib.activate_score_memory(
            id,
            Some(other.as_str()),
            key.as_str(),
            lib.drawing(id).unwrap().revision,
            saved,
            &serde_json::json!({})
        )
        .unwrap()
    );
    assert_eq!(lib.drawing(id).unwrap().strokes.len(), 1);
    assert_eq!(
        lib.drawing_for_version(id, &key, first, None).unwrap(),
        independent
    );
}
