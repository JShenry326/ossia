use super::*;

#[test]
#[ignore = "requires the bundled LilyPond engine"]
fn native_import_migrates_legacy_scores_and_preserves_original_bytes() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::default();
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let library = Library::open(&work.path().join("library")).unwrap();
    let import = |input: &[u8], confirmation: Option<&ContentHash>| {
        library
            .import(
                &engine,
                ImportRequest {
                    title: "Legacy score",
                    input,
                    format: InputFormat::Ly,
                    confirmation,
                    author: "test",
                },
                &context,
            )
            .unwrap()
    };
    let stopped = import(
        b"\\version \"2.14.0\"\n#(ly:set-option 'old-relative)",
        None,
    );
    assert_eq!(stopped.report.status, ImportStatus::Refused);
    assert!(
        stopped
            .report
            .blocking
            .iter()
            .any(|s| s.contains("old-relative"))
    );
    assert!(stopped.render.is_none() && stopped.document.is_none());
    assert!(stopped.report.confirmation.is_none());

    let input = b"\\version \"2.14.0\"\r\n\\score { { \\set subdivideBeams = ##t \\times 2/3 { c'4 d' e' } } \\layout {} }\r\n";
    let pending = import(input, None);
    assert_eq!(pending.report.status, ImportStatus::NeedsConfirmation);
    assert!(
        pending
            .report
            .losses
            .iter()
            .any(|s| s.contains("subdivideBeams"))
    );
    assert!(pending.report.playback_error.is_none());
    assert!(pending.document.is_none());
    assert_eq!(library.document_count().unwrap(), 0);
    let token = pending.report.confirmation.as_ref().unwrap();
    let accepted = import(input, Some(token));
    assert!(accepted.report.confirmed);
    assert_eq!(accepted.report.input_hash, ContentHash::of(input));
    assert_eq!(accepted.report.source_hash, pending.report.source_hash);
    let doc = accepted.document.unwrap();
    let path = Path::new(&doc.source_path);
    assert_eq!(
        fs::read(path.with_file_name("original").join("input.ly")).unwrap(),
        input
    );
    let source = fs::read_to_string(path).unwrap();
    assert!(source.contains(&format!("\\version \"{}\"", engine.lilypond_version())));
    assert!(source.contains("\\tuplet 3/2"));
    assert_eq!(source, pending.report.source.unwrap());
    let snapshot = library
        .version_snapshot(doc.head_version_id.unwrap())
        .unwrap();
    assert_eq!(snapshot.bytes(), source.as_bytes());

    let sor = include_bytes!("../../../../tests/fixtures/playback/sor-original.ly");
    let clean = import(sor, None);
    assert_eq!(
        clean.report.status,
        ImportStatus::Clean,
        "{:?}",
        clean.report.losses
    );
    assert_eq!(
        clean.report.lilypond_version.as_deref(),
        Some(engine.lilypond_version())
    );
    let doc = clean.document.unwrap();
    let path = Path::new(&doc.source_path);
    assert_eq!(
        fs::read(path.with_file_name("original").join("input.ly")).unwrap(),
        sor
    );
    let source = fs::read_to_string(path).unwrap();
    assert_eq!(source.matches("\\tuplet 3/2").count(), 2);
    assert!(clean.render.unwrap().midi.is_some());
    let recent = b"\\version \"2.26.0\"\r\n\\score { { c'1 } \\addlyrics { \\set stanza = \"1.\" la } \\layout {} }";
    let upgraded = import(recent, None);
    assert_eq!(
        upgraded.report.status,
        ImportStatus::Clean,
        "{:?}",
        upgraded.report.losses
    );
    let doc = upgraded.document.unwrap();
    let path = Path::new(&doc.source_path);
    assert_eq!(
        fs::read(path.with_file_name("original").join("input.ly")).unwrap(),
        recent
    );
    let source = fs::read_to_string(path).unwrap();
    assert!(source.contains(&format!("\\version \"{}\"", engine.lilypond_version())));
    assert!(source.contains(r#"\stanza "1.""#));
    assert_eq!(
        library
            .version_snapshot(doc.head_version_id.unwrap())
            .unwrap()
            .bytes(),
        source.as_bytes()
    );
    assert_eq!(library.document_count().unwrap(), 3);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_import_requires_version_and_confirms_unplayable_book() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let library = Library::open(&work.path().join("library")).unwrap();
    let import = |input: &[u8], confirmation: Option<&ContentHash>| {
        library
            .import(
                &engine,
                ImportRequest {
                    title: "test",
                    input,
                    format: InputFormat::Ly,
                    confirmation,
                    author: "test",
                },
                &RunContext::default(),
            )
            .unwrap()
    };
    let old = import(
        b"\\version \"2.13.99\"\n\\score { { c'1 } \\layout {} }",
        None,
    );
    assert_eq!(old.report.status, ImportStatus::Refused);
    assert!(old.report.blocking[0].contains("2.13.99"));
    assert_eq!(library.document_count().unwrap(), 0);
    let source = b"\\version \"2.26.0\"\n\\book { \\score { { c'1 } \\layout {} } }";
    let result = import(source, None);
    assert_eq!(result.report.status, ImportStatus::NeedsConfirmation);
    assert!(
        result
            .report
            .playback_error
            .as_ref()
            .unwrap()
            .message
            .contains("\\book")
    );
    assert_eq!(library.document_count().unwrap(), 0);
    let accepted = import(source, result.report.confirmation.as_ref());
    assert!(accepted.document.is_some());
    assert_eq!(library.document_count().unwrap(), 1);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_import_expectation_rejects_before_publishing_a_version() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let library = Library::open(&work.path().join("library")).unwrap();
    let low = "\\version \"2.26.0\"\nMusic = { \\time 4/4 c4 d e f | g4 a b c' | }\n\\score { \\new Staff \\Music \\layout {} \\midi {} }";
    let expect = MusicExpectation {
        note_count: Some(8),
        tracks: vec![TrackExpectation {
            track: 1,
            channel: 0,
            pitches: Some(vec![60, 62, 64, 65, 67, 69, 71, 72]),
            notes: None,
        }],
    };
    let error = library
        .import_with_expect(
            &engine,
            ImportRequest {
                title: "low scale",
                input: low.as_bytes(),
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

    let high = "\\version \"2.26.0\"\nMusic = \\relative c' { \\time 4/4 c4 d e f | g a b c }\n\\score { \\new Staff \\Music \\layout {} \\midi {} }";
    let imported = library
        .import_with_expect(
            &engine,
            ImportRequest {
                title: "high scale",
                input: high.as_bytes(),
                format: InputFormat::Ly,
                confirmation: None,
                author: "test",
            },
            Some(&expect),
            &RunContext::default(),
        )
        .unwrap();
    assert!(imported.document.unwrap().head_version_id.is_some());
    assert_eq!(library.document_count().unwrap(), 1);
}
