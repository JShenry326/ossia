use super::*;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_convert_ly_migrates_an_independent_candidate() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::default();
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let source = b"\\version \"2.14.2\"\n\\score { { \\times 2/3 { c'4 d' e' } } \\layout {} }\n";
    let report = engine.migrate_lilypond(source, &context).unwrap();
    assert_eq!(report.status, ImportStatus::Clean, "{:?}", report.blocking);
    assert_eq!(report.input_hash, ContentHash::of(source));
    let candidate = report.source.unwrap();
    assert!(candidate.contains(&format!("\\version \"{LILYPOND_VERSION}\"")));
    assert!(candidate.contains("\\tuplet 3/2"));
    assert!(
        engine
            .migrate_lilypond(b"\\version \"999.0.0\"", &context)
            .is_err()
    );
    assert!(engine.migrate_lilypond(b"{ c'1 }", &context).is_err());
    let snapshot = SourceSnapshot::new(DocumentId::new(), candidate.into_bytes()).unwrap();
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg, RenderFormat::Midi],
                point_and_click: true,
            },
            &work.path().join("assets"),
            &context,
        )
        .unwrap();
    assert!(
        render.format_errors.is_empty(),
        "{:?}",
        render.format_errors
    );
    assert!(!render.pages.is_empty());
    let midi = fs::read(work.path().join("assets").join(render.midi.unwrap().path)).unwrap();
    let midi = ossia_score::parse_midi(&midi).unwrap();
    let ossia_score::MidiDivision::Ppqn { ticks_per_quarter } = midi.division else {
        panic!("expected metrical timing");
    };
    let span = u64::from(ticks_per_quarter) * 2 / 3;
    let notes: Vec<_> = midi
        .tracks
        .iter()
        .flat_map(|track| &track.notes)
        .map(|n| (n.note, n.time, n.duration))
        .collect();
    assert_eq!(
        notes,
        [
            (60, 0, Some(span)),
            (62, span, Some(span)),
            (64, 2 * span, Some(span))
        ]
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_conversion_compilation_cache_and_original_mapping() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    fn copy_tree(from: &std::path::Path, to: &std::path::Path) {
        fs::create_dir(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &to.join(entry.file_name()));
            } else {
                let target = to.join(entry.file_name());
                fs::copy(entry.path(), &target).unwrap();
                // Preserve the installer's ordering of Guile sources and compiled modules.
                // Copy order alone can make a .scm newer than its .go on Linux.
                fs::File::options()
                    .read(true)
                    .write(cfg!(windows))
                    .open(target)
                    .unwrap()
                    .set_modified(entry.metadata().unwrap().modified().unwrap())
                    .unwrap();
            }
        }
    }
    let relocated = work.path().join("中文 engine with spaces");
    copy_tree(&root, &relocated);
    let root = relocated;
    let scratch = work.path().join("中文 scratch");
    let mut context = RunContext::new(Duration::from_secs(180));
    context.musicxml_converter = Some(ossia_types::MusicXmlConverter::LilyPond);
    let engine = Engine::verify(&root, &scratch, &context).unwrap();
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
    let document = "10000000-0000-4000-8000-000000000001".parse().unwrap();
    let options = CompileOptions {
        formats: vec![RenderFormat::Svg, RenderFormat::Pdf, RenderFormat::Midi],
        point_and_click: true,
    };
    let assets = work.path().join("产物 assets");
    let mut evidence = Vec::new();
    for (file, format, expected) in [
        ("polyphonic-pages.ly", InputFormat::Ly, ImportStatus::Clean),
        ("unicode-crlf-bom.ly", InputFormat::Ly, ImportStatus::Clean),
        ("standard-include.ly", InputFormat::Ly, ImportStatus::Clean),
        (
            "xml-clean.musicxml",
            InputFormat::MusicXml,
            ImportStatus::Clean,
        ),
        ("xml-clean.mxl", InputFormat::Mxl, ImportStatus::Clean),
        (
            "xml-rehearsal.musicxml",
            InputFormat::MusicXml,
            ImportStatus::Clean,
        ),
        (
            "xml-loss.musicxml",
            InputFormat::MusicXml,
            ImportStatus::NeedsConfirmation,
        ),
        (
            "xml-negative-skip.musicxml",
            InputFormat::MusicXml,
            ImportStatus::NeedsConfirmation,
        ),
        (
            "midi-valid.mid",
            InputFormat::Midi,
            ImportStatus::NeedsConfirmation,
        ),
    ] {
        let bytes = fs::read(fixtures.join("inputs").join(file)).unwrap();
        let before = ContentHash::of(&bytes);
        let report = engine.convert(&bytes, format, None, &context).unwrap();
        assert_eq!(report.status, expected, "{file}: {report:?}");
        if file == "xml-negative-skip.musicxml" {
            assert!(report.confirmation.is_some());
            assert!(
                report
                    .losses
                    .iter()
                    .any(|line| line.contains("overlap within one MusicXML voice (measures: 1)"))
            );
            assert!(
                !report
                    .losses
                    .iter()
                    .any(|line| line.contains("Negative skip"))
            );
        }
        if format == InputFormat::Midi {
            assert!(report.confirmation.is_some());
            assert!(
                report
                    .losses
                    .iter()
                    .any(|loss| loss.contains("quantized the original MIDI timing"))
            );
        }
        let again = engine.convert(&bytes, format, None, &context).unwrap();
        assert_eq!(
            report.source, again.source,
            "conversion source must not depend on scratch path"
        );
        assert_eq!(report.confirmation, again.confirmation);
        if expected == ImportStatus::Refused {
            assert!(report.source.is_none());
            assert_eq!(
                engine
                    .convert(&bytes, format, Some(&before), &context)
                    .unwrap_err()
                    .code,
                ErrorCode::ImportRefused
            );
            evidence.push(json!({"input":file,"report":report}));
            continue;
        }
        if let Some(token) = &report.confirmation {
            let confirmed = engine
                .convert(&bytes, format, Some(token), &context)
                .unwrap();
            assert!(confirmed.confirmed);
            assert_eq!(
                engine
                    .convert(&bytes, format, Some(&before), &context)
                    .unwrap_err()
                    .code,
                ErrorCode::Conflict
            );
        }
        let source = report.source.as_ref().unwrap();
        let snapshot = SourceSnapshot::new(document, source.as_bytes().to_vec()).unwrap();
        let manifest = engine
            .compile(&snapshot, &options, &assets, &context)
            .unwrap();
        assert!(!manifest.pages.is_empty(), "{file}: {manifest:?}");
        assert!(manifest.midi.is_some(), "{file}: {manifest:?}");
        // macOS can substitute LastResort for the emoji in the BOM fixture.
        // The PDF must then be rejected without losing the SVG or MIDI.
        if cfg!(target_os = "macos") && file == "unicode-crlf-bom.ly" && manifest.pdf.is_none() {
            let [failure] = manifest.format_errors.as_slice() else {
                panic!("{file}: {manifest:?}");
            };
            assert_eq!(failure.format, RenderFormat::Pdf);
            assert_eq!(failure.error.code, ErrorCode::CompileFailed);
            assert_eq!(failure.error.detail.as_ref().unwrap()["reason"], "pdf-font");
            assert!(failure.error.message.contains("missing glyphs"));
        } else {
            assert!(manifest.pdf.is_some(), "{file}: {manifest:?}");
            assert!(manifest.format_errors.is_empty(), "{file}: {manifest:?}");
        }
        if file == "polyphonic-pages.ly" {
            assert_eq!(manifest.pages.len(), 2);
        }
        let index = ossia_score::build_index(source);
        let svg: Vec<_> = manifest
            .pages
            .iter()
            .map(|p| fs::read_to_string(assets.join(&p.artifact.path)).unwrap())
            .collect();
        let pages: Vec<_> = svg
            .iter()
            .enumerate()
            .map(|(i, s)| ossia_score::SvgPage {
                page: i as u32 + 1,
                svg: s,
            })
            .collect();
        let layout = ossia_score::build_layout(&index, &pages).unwrap();
        assert!(
            layout
                .pages
                .iter()
                .any(|p| p.elements.iter().any(|e| e.anchor.is_some())),
            "{file}: missing anchors"
        );
        for page in &layout.pages {
            for anchor in page.elements.iter().filter_map(|e| e.anchor.as_ref()) {
                assert!(
                    ossia_score::SourceMap::new(source)
                        .anchor_byte(anchor.line, anchor.char_offset)
                        .is_some(),
                    "{file}: {anchor:?}"
                );
            }
        }
        for text in &svg {
            assert!(!text.contains(&work.path().to_string_lossy().to_string()));
        }
        let fresh = Engine::verify(&root, &scratch, &context).unwrap();
        assert_eq!(
            fresh
                .compile(&snapshot, &options, &assets, &context)
                .unwrap(),
            manifest
        );
        let first = assets.join(&manifest.pages[0].artifact.path);
        fs::write(&first, "damaged").unwrap();
        assert_eq!(
            engine
                .compile(&snapshot, &CompileOptions::default(), &assets, &context)
                .unwrap()
                .pages,
            manifest.pages
        );
        fs::remove_file(&first).unwrap();
        assert_eq!(
            engine
                .compile(&snapshot, &CompileOptions::default(), &assets, &context)
                .unwrap()
                .pages,
            manifest.pages
        );
        assert_eq!(snapshot.bytes(), source.as_bytes());
        assert_eq!(
            ContentHash::of(&fs::read(fixtures.join("inputs").join(file)).unwrap()),
            before
        );
        evidence.push(json!({"input":file,"report":report,"render":manifest,"sourceUnchanged":true,"cacheAfterRestart":true,"damagedAndMissingRebuilt":true}));
    }
    // A source error after the derivation point must still refer to original source bytes.
    let invalid = "\\version \"2.26.0\"\r\n\\pointAndClickOff\r\n\\score { { \\mark \\markup { \"中文😀\" }\t\\unknownProbe c'1 } \\layout {} }\r\n";
    let snapshot = SourceSnapshot::new(document, invalid.as_bytes().to_vec()).unwrap();
    let result = engine
        .compile(&snapshot, &options, &assets, &context)
        .unwrap();
    assert!(!result.format_errors.is_empty());
    assert!(
        result.diagnostics.iter().any(|d| d
            .position
            .is_some_and(|p| invalid[p.byte..].starts_with("\\unknownProbe"))),
        "{result:?}"
    );
    assert!(fs::read_dir(&scratch).unwrap().next().is_none());
    if let Some(output) = std::env::var_os("OSSIA_NATIVE_EVIDENCE") {
        fs::write(output, format!("{}\n", serde_json::to_string_pretty(&json!({"target":host_target().unwrap(),"engineBuildId":engine.build_id(),"cases":evidence,"diagnosticSourceMapping":true,"relocatedResourcesWithUnicodeAndSpaces":true})).unwrap())).unwrap();
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn omr_conversion_can_drop_musicxml_page_layout() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let source = br#"<?xml version="1.0" encoding="UTF-8"?>
<score-partwise version="4.0">
  <defaults>
    <scaling><millimeters>6.4347</millimeters><tenths>40</tenths></scaling>
    <page-layout>
      <page-height>2006</page-height>
      <page-width>1465</page-width>
    </page-layout>
  </defaults>
  <part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list>
  <part id="P1">
    <measure number="1">
      <attributes><divisions>1</divisions><key><fifths>0</fifths></key><time><beats>4</beats><beat-type>4</beat-type></time><clef><sign>G</sign><line>2</line></clef></attributes>
      <note><pitch><step>C</step><octave>4</octave></pitch><duration>4</duration><type>whole</type></note>
    </measure>
  </part>
</score-partwise>
"#;
    let mut context = RunContext::default();
    context.musicxml_converter = Some(MusicXmlConverter::LilyPond);
    let layout = engine
        .convert(source, InputFormat::MusicXml, None, &context)
        .unwrap();
    assert!(layout.source.unwrap().contains("paper-width"));
    let compact = engine
        .convert_with_options(
            source,
            InputFormat::MusicXml,
            None,
            &context,
            ConvertOptions {
                ignore_page_layout: true,
                ..ConvertOptions::default()
            },
        )
        .unwrap();
    let compact = compact.source.unwrap();
    assert!(!compact.contains("paper-width"));
    assert!(!compact.contains("paper-height"));
}
