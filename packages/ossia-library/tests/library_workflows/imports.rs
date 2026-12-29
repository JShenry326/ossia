use super::*;

#[test]
fn import_expectation_failure_does_not_publish_a_document() {
    let root = tempfile::tempdir().unwrap();
    let library = Library::open(root.path()).unwrap();
    let engine = TestEngine::default();
    let expect = MusicExpectation {
        note_count: Some(2),
        tracks: vec![],
    };
    let error = library
        .import_with_expect(
            &engine,
            ImportRequest {
                title: "scale",
                input: b"c'1",
                format: InputFormat::Ly,
                confirmation: None,
                author: "test",
            },
            Some(&expect),
            &RunContext::default(),
        )
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidInput);
    assert_eq!(
        error.detail.as_ref().unwrap()["verification"]["status"],
        "failed"
    );
    assert_eq!(library.document_count().unwrap(), 0);

    library
        .import(
            &engine,
            ImportRequest {
                title: "scale",
                input: b"c'1",
                format: InputFormat::Ly,
                confirmation: None,
                author: "test",
            },
            &RunContext::default(),
        )
        .unwrap();
    assert_eq!(library.document_count().unwrap(), 1);
}

#[test]
fn failed_converted_import_returns_source_without_document() {
    let root = tempfile::tempdir().unwrap();
    let library = Library::open(root.path()).unwrap();
    let engine = TestEngine::default();
    let error = library
        .import(
            &engine,
            ImportRequest {
                title: "broken",
                input: b"broken-musicxml",
                format: InputFormat::MusicXml,
                confirmation: None,
                author: "test",
            },
            &RunContext::default(),
        )
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::CompileFailed);
    let detail = error.detail.unwrap();
    assert_eq!(detail["report"]["source"], "BROKEN");
    assert_eq!(detail["formatErrors"][0]["format"], "svg");
    assert_eq!(library.document_count().unwrap(), 0);
}

#[test]
fn three_import_formats_preserve_original_bytes_and_utf8_source() {
    let root = tempfile::tempdir().unwrap();
    let library = Library::open(root.path()).unwrap();
    let engine = TestEngine::default();
    for (input, format, name) in [
        (b"\xef\xbb\xbfA\r\n".as_slice(), InputFormat::Ly, "input.ly"),
        (
            b"<xml/>".as_slice(),
            InputFormat::MusicXml,
            "input.musicxml",
        ),
        (b"mxl".as_slice(), InputFormat::Mxl, "input.mxl"),
        (b"midi".as_slice(), InputFormat::Midi, "input.mid"),
    ] {
        let result = library
            .import(
                &engine,
                ImportRequest {
                    title: "../untrusted",
                    input,
                    format,
                    confirmation: None,
                    author: "test",
                },
                &RunContext::default(),
            )
            .unwrap();
        let doc = result.document.unwrap();
        let original = Path::new(&doc.source_path)
            .parent()
            .unwrap()
            .join("original")
            .join(name);
        assert_eq!(fs::read(original).unwrap(), input);
        let version = library.history(doc.document_id).unwrap().pop().unwrap();
        let snapshot = library.version_snapshot(version.version_id).unwrap();
        assert_eq!(snapshot.bytes(), fs::read(&doc.source_path).unwrap());
        if format == InputFormat::Ly {
            assert_eq!(snapshot.bytes(), input);
        }
        assert!(!doc.dirty);
    }
    assert_eq!(library.list_documents().unwrap().len(), 4);
    assert_eq!(
        library
            .import(
                &engine,
                ImportRequest {
                    title: "invalid",
                    input: &[0xff],
                    format: InputFormat::Ly,
                    confirmation: None,
                    author: "test"
                },
                &RunContext::default()
            )
            .unwrap_err()
            .code,
        ErrorCode::InvalidEncoding
    );
}

#[test]
fn playback_failure_requires_a_confirmation_bound_to_the_input() {
    let root = tempfile::tempdir().unwrap();
    let library = Library::open(root.path()).unwrap();
    let engine = TestEngine::default();
    let import = |input: &[u8], confirmation: Option<&ContentHash>| {
        library.import(
            &engine,
            ImportRequest {
                title: "view only",
                input,
                format: InputFormat::Ly,
                confirmation,
                author: "test",
            },
            &RunContext::default(),
        )
    };
    let candidate = import(b"NO_MIDI", None).unwrap();
    assert_eq!(candidate.report.status, ImportStatus::NeedsConfirmation);
    assert!(candidate.document.is_none());
    assert_eq!(
        candidate.report.playback_error.as_ref().unwrap().message,
        "MIDI unavailable"
    );
    assert_eq!(library.document_count().unwrap(), 0);
    let token = candidate.report.confirmation.unwrap();
    assert_eq!(
        import(b"NO_MIDI changed", Some(&token)).unwrap_err().code,
        ErrorCode::Conflict
    );
    assert_eq!(library.document_count().unwrap(), 0);
    let accepted = import(b"NO_MIDI", Some(&token)).unwrap();
    assert!(accepted.report.confirmed);
    assert!(accepted.document.is_some());
    assert_eq!(library.document_count().unwrap(), 1);
}

#[test]
fn jianpu_requires_playback_to_import_and_commit() {
    let source = "% ossia:notation=jianpu\nc'1";
    let f = Fixture::source(source);
    let bad = format!("{source} % NO_MIDI");
    let import = |input: &str, context: &RunContext| {
        f.library.import(
            &f.engine,
            ImportRequest {
                title: "Jianpu",
                input: input.as_bytes(),
                format: InputFormat::Ly,
                confirmation: None,
                author: "test",
            },
            context,
        )
    };
    assert_eq!(
        import(&bad, &RunContext::default()).unwrap_err().message,
        "MIDI unavailable"
    );
    let cancelled = RunContext::default();
    cancelled.cancellation.cancel();
    assert_eq!(
        import(source, &cancelled).unwrap_err().code,
        ErrorCode::Cancelled
    );
    assert_eq!(f.library.document_count().unwrap(), 1);

    let edit = f.begin();
    let hash = f.write(&bad);
    let check = f.library.check(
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
    );
    assert_eq!(check.err().unwrap().message, "MIDI unavailable");
    assert!(f.commit(&edit, &hash).is_err());
    assert_eq!(
        f.library
            .get_document(f.doc.document_id)
            .unwrap()
            .head_version_id,
        f.doc.head_version_id
    );
}

#[test]
fn loss_confirmation_and_refusal_never_publish_unconfirmed_documents() {
    let root = tempfile::tempdir().unwrap();
    let library = Library::open(root.path()).unwrap();
    let engine = TestEngine::default();
    for input in [b"loss".as_slice(), b"refused".as_slice()] {
        let result = library
            .import(
                &engine,
                ImportRequest {
                    title: "test",
                    input,
                    format: InputFormat::MusicXml,
                    confirmation: None,
                    author: "test",
                },
                &RunContext::default(),
            )
            .unwrap();
        assert!(result.document.is_none());
        assert!(library.list_documents().unwrap().is_empty());
        assert!(!root.path().join("documents").exists());
        if let Some(token) = result.report.confirmation {
            assert_eq!(
                library
                    .import(
                        &engine,
                        ImportRequest {
                            title: "test",
                            input,
                            format: InputFormat::MusicXml,
                            confirmation: Some(&ContentHash::of(b"wrong")),
                            author: "test"
                        },
                        &RunContext::default()
                    )
                    .unwrap_err()
                    .code,
                ErrorCode::Conflict
            );
            assert!(
                library
                    .import(
                        &engine,
                        ImportRequest {
                            title: "test",
                            input,
                            format: InputFormat::MusicXml,
                            confirmation: Some(&token),
                            author: "test"
                        },
                        &RunContext::default()
                    )
                    .unwrap()
                    .document
                    .is_some()
            );
            break;
        }
    }
    let refused = library
        .import(
            &engine,
            ImportRequest {
                title: "refused",
                input: b"refused",
                format: InputFormat::MusicXml,
                confirmation: None,
                author: "test",
            },
            &RunContext::default(),
        )
        .unwrap();
    assert_eq!(refused.report.status, ImportStatus::Refused);
    assert!(refused.document.is_none());
    assert_eq!(library.list_documents().unwrap().len(), 1);
}

#[test]
fn invalid_handwritten_import_is_not_published() {
    let root = tempfile::tempdir().unwrap();
    let library = Library::open(root.path()).unwrap();
    let result = library.import(
        &TestEngine::default(),
        ImportRequest {
            title: "broken",
            input: b"BROKEN",
            format: InputFormat::Ly,
            confirmation: None,
            author: "test",
        },
        &RunContext::default(),
    );
    assert_eq!(result.unwrap_err().code, ErrorCode::CompileFailed);
    assert_eq!(library.document_count().unwrap(), 0);
}

#[test]
fn musicxml_slur_render_warnings_are_in_import_report() {
    let engine = TestEngine::default();
    let context = RunContext::default();
    let mut report = engine
        .convert(b"source", InputFormat::MusicXml, None, &context)
        .unwrap();
    report.musicxml_converter = Some(MusicXmlConverter::Ossia);
    let snapshot = SourceSnapshot::new(
        DocumentId::new(),
        report.source.as_ref().unwrap().as_bytes().to_vec(),
    )
    .unwrap();
    let temp = tempfile::tempdir().unwrap();
    let mut render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg],
                point_and_click: true,
            },
            temp.path(),
            &context,
        )
        .unwrap();
    render.diagnostics.push(Diagnostic {
        severity: Severity::Warning,
        message: "unterminated slur".into(),
        raw_position: None,
        position: None,
    });
    add_recognition_render_diagnostics(&mut report, &render).unwrap();
    assert_eq!(report.status, ImportStatus::NeedsConfirmation);
    assert!(report.losses.iter().any(|loss| loss == "unterminated slur"));
    assert_eq!(report.diagnostics.len(), 1);
    let confirmation = report.confirmation.clone();
    add_recognition_render_diagnostics(&mut report, &render).unwrap();
    assert_eq!(report.diagnostics.len(), 1);
    assert_eq!(report.confirmation, confirmation);
}
