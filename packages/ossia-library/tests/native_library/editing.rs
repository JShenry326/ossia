use super::*;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_import_edit_check_commit_restore_and_reopen() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("中文 library with spaces");
    let engine = Engine::verify(
        &root,
        &work.path().join("独立 scratch"),
        &RunContext::default(),
    )
    .unwrap();
    let library = Library::open(&home).unwrap();
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/inputs");
    let mut cases = vec![];
    let mut conversion = RunContext::default();
    conversion.musicxml_converter = Some(MusicXmlConverter::LilyPond);
    for (file, format, original_name) in [
        ("inline-staff.ly", InputFormat::Ly, "input.ly"),
        (
            "xml-clean.musicxml",
            InputFormat::MusicXml,
            "input.musicxml",
        ),
        ("xml-clean.mxl", InputFormat::Mxl, "input.mxl"),
        ("midi-valid.mid", InputFormat::Midi, "input.mid"),
    ] {
        let input = fs::read(fixtures.join(file)).unwrap();
        let import = |confirmation: Option<&ContentHash>| {
            library
                .import(
                    &engine,
                    ImportRequest {
                        title: file,
                        input: &input,
                        format,
                        confirmation,
                        author: "native-test",
                    },
                    &conversion,
                )
                .unwrap()
        };
        let mut imported = import(None);
        if format == InputFormat::Midi {
            assert_eq!(imported.report.status, ImportStatus::NeedsConfirmation);
            assert!(!imported.report.confirmed);
            assert!(imported.document.is_none());
            assert!(
                imported
                    .report
                    .losses
                    .iter()
                    .any(|loss| loss.contains("quantized the original MIDI timing"))
            );
            let token = imported.report.confirmation.as_ref().unwrap();
            let confirmed = import(Some(token));
            assert!(confirmed.report.confirmed);
            assert_eq!(confirmed.report.source_hash, imported.report.source_hash);
            imported = confirmed;
        } else {
            assert_eq!(imported.report.status, ImportStatus::Clean, "{file}");
        }
        let doc = imported.document.unwrap();
        let initial = doc.head_version_id.unwrap();
        let original = fs::read(&doc.source_path).unwrap();
        let edit = library
            .begin_edit(BeginEditRequest {
                document_id: doc.document_id,
                base_version_id: Some(initial),
                expected_source_hash: &doc.source_hash,
                author: "native-agent",
                target_measures: None,
                adopt_workspace: false,
            })
            .unwrap();
        let mut changed = String::from_utf8(original.clone()).unwrap();
        if format == InputFormat::Ly {
            assert!(changed.contains("c'1"));
            changed = changed.replacen("c'1", "e'1", 1);
        } else {
            changed.push_str("\n% P03 fixed snapshot edit\n");
        }
        fs::write(&doc.source_path, changed.as_bytes()).unwrap();
        let hash = ContentHash::of(changed.as_bytes());
        let options = CompileOptions {
            formats: vec![RenderFormat::Svg, RenderFormat::Pdf, RenderFormat::Midi],
            point_and_click: true,
        };
        let checked = library
            .check(
                &engine,
                CheckRequest {
                    expect: None,
                    reference: None,
                    document_id: doc.document_id,
                    edit_id: Some(edit.edit_id),
                    expected_source_hash: &hash,
                    options: &options,
                },
                &RunContext::default(),
            )
            .unwrap();
        assert_eq!(
            checked.job.state,
            JobState::Done,
            "{file}: {:?}",
            checked.render
        );
        assert!(checked.current);
        assert!(checked.render.pdf.is_some());
        assert!(checked.render.midi.is_some());
        let version = library
            .commit(CommitRequest {
                edit_id: edit.edit_id,
                base_version_id: Some(initial),
                expected_source_hash: &hash,
                summary: "Native checked change",
            })
            .unwrap();
        assert_eq!(version.seq, 2);
        assert_eq!(version.parent_version_id, Some(initial));
        assert_eq!(
            library
                .version_snapshot(version.version_id)
                .unwrap()
                .bytes(),
            changed.as_bytes()
        );
        assert_eq!(fs::read(&doc.source_path).unwrap(), changed.as_bytes());
        let restored = library
            .restore(
                &engine,
                RestoreRequest {
                    target_version_id: initial,
                    base_version_id: Some(version.version_id),
                    expected_source_hash: &hash,
                    discard_current_edit: false,
                    author: "native-test",
                    summary: "Restore initial",
                },
                &RunContext::default(),
            )
            .unwrap();
        assert_eq!(restored.seq, 3);
        assert_eq!(restored.parent_version_id, Some(version.version_id));
        assert_eq!(restored.source_hash, doc.source_hash);
        assert_eq!(fs::read(&doc.source_path).unwrap(), original);
        assert_eq!(
            fs::read(
                Path::new(&doc.source_path)
                    .parent()
                    .unwrap()
                    .join("original")
                    .join(original_name)
            )
            .unwrap(),
            input
        );
        assert!(!library.get_document(doc.document_id).unwrap().dirty);
        cases.push(json!({"input":file,"sourceHash":doc.source_hash,"editedSourceHash":hash,"restoredSourceHash":restored.source_hash,"versions":3,"svgPages":checked.render.pages.len(),"pdf":checked.render.pdf.is_some(),"midi":checked.render.midi.is_some()}));
    }
    let loss = fs::read(fixtures.join("xml-loss.musicxml")).unwrap();
    let pending = library
        .import(
            &engine,
            ImportRequest {
                title: "loss",
                input: &loss,
                format: InputFormat::MusicXml,
                confirmation: None,
                author: "native-test",
            },
            &conversion,
        )
        .unwrap();
    assert_eq!(pending.report.status, ImportStatus::NeedsConfirmation);
    assert!(pending.document.is_none());
    let confirmation = pending.report.confirmation.unwrap();
    let accepted = library
        .import(
            &engine,
            ImportRequest {
                title: "confirmed loss",
                input: &loss,
                format: InputFormat::MusicXml,
                confirmation: Some(&confirmation),
                author: "native-test",
            },
            &conversion,
        )
        .unwrap();
    assert!(accepted.report.confirmed);
    assert!(accepted.document.unwrap().head_version_id.is_some());
    let negative_input = fs::read(fixtures.join("xml-negative-skip.musicxml")).unwrap();
    let negative = library
        .import(
            &engine,
            ImportRequest {
                title: "negative skip",
                input: &negative_input,
                format: InputFormat::MusicXml,
                confirmation: None,
                author: "native-test",
            },
            &conversion,
        )
        .unwrap();
    assert_eq!(negative.report.status, ImportStatus::NeedsConfirmation);
    assert!(negative.document.is_none());
    assert!(
        negative
            .report
            .losses
            .iter()
            .any(|loss| loss.contains("overlap within one MusicXML voice (measures: 1)"))
    );
    let broken = b"\\version \"2.26.0\"\n\\score { { c'1 \\unknownPThreeCommand } \\layout {} }\n";
    let import_ly = |input: &[u8]| {
        library.import(
            &engine,
            ImportRequest {
                title: "repairable",
                input,
                format: InputFormat::Ly,
                confirmation: None,
                author: "native-test",
            },
            &RunContext::default(),
        )
    };
    let before = library.document_count().unwrap();
    let error = import_ly(broken).unwrap_err();
    assert_eq!(error.code, ErrorCode::CompileFailed);
    assert_eq!(library.document_count().unwrap(), before);
    let detail = error.detail.unwrap();
    let candidate = detail["report"]["source"].as_str().unwrap();
    assert_eq!(
        candidate,
        std::str::from_utf8(broken)
            .unwrap()
            .replace("2.26.0", engine.lilypond_version())
    );
    let fixed = candidate.replace(r" \unknownPThreeCommand", "");
    let repaired = import_ly(fixed.as_bytes()).unwrap().document.unwrap();
    let fixed_version = library
        .history(repaired.document_id)
        .unwrap()
        .pop()
        .unwrap();
    assert_eq!(Some(fixed_version.version_id), repaired.head_version_id);
    assert_eq!(fixed_version.origin, VersionOrigin::Import);
    assert_eq!(fixed_version.seq, 1);
    drop(library);
    let library = Library::open(&home).unwrap();
    assert_eq!(library.list_documents().unwrap().len(), 6);
    for doc in library.list_documents().unwrap() {
        assert!(!doc.dirty);
        assert!(doc.last_successful_render.is_some());
    }
    let evidence = json!({"target":format!("{}-{}",std::env::consts::OS,std::env::consts::ARCH),"engineBuildId":engine.build_id(),"cases":cases,"lossConfirmation":true,"refusedPublished":false,"repairableImport":true,"reopenedDocuments":6});
    if let Some(path) = std::env::var_os("OSSIA_NATIVE_EVIDENCE") {
        fs::write(
            path,
            format!("{}\n", serde_json::to_string_pretty(&evidence).unwrap()),
        )
        .unwrap();
    }
}
