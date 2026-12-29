use super::*;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_ossia_converter_lyrics_render_and_measures_are_locatable() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::new(Duration::from_secs(180));
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let xml = include_str!("../../../../tests/fixtures/musicxml-conversion/expressions.musicxml");
    let source = ossia_musicxml2ly::convert(xml, Default::default()).unwrap();
    let index = ossia_score::build_index(&source);
    assert_eq!(index.measure_count(), Ok(1), "{index:#?}");
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let assets = work.path().join("assets");
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg, RenderFormat::Midi],
                point_and_click: true,
            },
            &assets,
            &context,
        )
        .unwrap();
    assert!(
        render.format_errors.is_empty(),
        "{:?}",
        render.format_errors
    );
    let svg = fs::read_to_string(assets.join(&render.pages[0].artifact.path)).unwrap();
    assert!(svg.contains("Hello") && svg.contains("world"));
    assert!(
        !render
            .diagnostics
            .iter()
            .any(|d| d.message.contains("alignBelowContext"))
    );
    let midi = ossia_score::parse_midi(&fs::read(assets.join(render.midi.unwrap().path)).unwrap())
        .unwrap();
    let layout = ossia_score::build_layout(
        &index,
        &[ossia_score::SvgPage {
            page: render.pages[0].page,
            svg: &svg,
        }],
    )
    .unwrap();
    let playback =
        ossia_score::build_playback(&index, &layout, &midi, ContentHash::of(source.as_bytes()))
            .unwrap();
    assert_eq!(
        playback
            .notes
            .iter()
            .map(|note| note.pitch)
            .collect::<Vec<_>>(),
        [67, 69, 67, 69],
        "the repeat signs enclose the single written measure"
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_overfull_piano_keeps_measure_and_playback_boundaries_aligned() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::new(Duration::from_secs(180));
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let xml =
        include_str!("../../../../tests/fixtures/musicxml-conversion/overfull-piano.musicxml");
    let source = ossia_musicxml2ly::convert(xml, Default::default()).unwrap();
    let index = ossia_score::build_index(&source);
    assert_eq!(index.measure_count(), Ok(3));
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let assets = work.path().join("assets");
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg, RenderFormat::Midi],
                point_and_click: true,
            },
            &assets,
            &context,
        )
        .unwrap();
    assert!(
        render.format_errors.is_empty(),
        "{:?}",
        render.format_errors
    );
    let svg = fs::read_to_string(assets.join(&render.pages[0].artifact.path)).unwrap();
    let midi = ossia_score::parse_midi(&fs::read(assets.join(render.midi.unwrap().path)).unwrap())
        .unwrap();
    let ppqn = match midi.division {
        ossia_score::MidiDivision::Ppqn { ticks_per_quarter } => u64::from(ticks_per_quarter),
        _ => panic!("expected PPQN timing"),
    };
    let third_bar = ppqn * 25 / 4;
    for pitch in [53, 77] {
        assert!(
            midi.tracks
                .iter()
                .flat_map(|track| &track.notes)
                .any(|note| note.note == pitch && note.time == third_bar),
            "pitch {pitch}, tick {third_bar}"
        );
    }
    let layout = ossia_score::build_layout(
        &index,
        &[ossia_score::SvgPage {
            page: render.pages[0].page,
            svg: &svg,
        }],
    )
    .unwrap();
    let playback =
        ossia_score::build_playback(&index, &layout, &midi, ContentHash::of(source.as_bytes()))
            .unwrap();
    assert_eq!(
        playback
            .systems
            .iter()
            .map(|system| system.measure_end)
            .max(),
        Some(3)
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_unmarked_tuplet_retains_musicxml_timing() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::new(Duration::from_secs(180));
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let xml =
        include_str!("../../../../tests/fixtures/musicxml-conversion/unmarked-tuplet.musicxml");
    let source = ossia_musicxml2ly::convert(xml, Default::default()).unwrap();
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let assets = work.path().join("assets");
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Midi],
                point_and_click: true,
            },
            &assets,
            &context,
        )
        .unwrap();
    let midi = ossia_score::parse_midi(&fs::read(assets.join(render.midi.unwrap().path)).unwrap())
        .unwrap();
    let ppqn = match midi.division {
        ossia_score::MidiDivision::Ppqn { ticks_per_quarter } => u64::from(ticks_per_quarter),
        _ => panic!("expected PPQN"),
    };
    let notes: Vec<_> = midi.tracks.iter().flat_map(|track| &track.notes).collect();
    for (pitch, start, length) in [
        (69, ppqn * 5 / 2, ppqn / 3),
        (71, ppqn * 17 / 6, ppqn / 6),
        (72, ppqn * 3, ppqn * 3),
    ] {
        assert!(
            notes.iter().any(|note| note.note == pitch
                && note.time == start
                && note.duration == Some(length)),
            "missing {pitch} at {start} for {length}: {notes:?}"
        );
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_ossia_converter_repaired_beam_playback_is_locatable() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::new(Duration::from_secs(180));
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let xml = r#"<score-partwise version="4.0"><part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list><part id="P1"><measure number="1"><attributes><divisions>2</divisions><time><beats>2</beats><beat-type>4</beat-type></time></attributes>
<note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><type>eighth</type><beam number="1">begin</beam></note>
<note><pitch><step>D</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><type>eighth</type><beam number="1">continue</beam></note>
<note><pitch><step>E</step><octave>4</octave></pitch><duration>2</duration><voice>1</voice><type>quarter</type></note></measure></part></score-partwise>"#;
    let source = ossia_musicxml2ly::convert(xml, Default::default()).unwrap();
    let index = ossia_score::build_index(&source);
    assert_eq!(index.measure_count(), Ok(1), "{index:#?}");
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let assets = work.path().join("assets");
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg, RenderFormat::Midi],
                point_and_click: true,
            },
            &assets,
            &context,
        )
        .unwrap();
    assert!(
        render.format_errors.is_empty(),
        "{:?}",
        render.format_errors
    );
    let svg = fs::read_to_string(assets.join(&render.pages[0].artifact.path)).unwrap();
    assert!(!svg.is_empty());
    let midi = ossia_score::parse_midi(&fs::read(assets.join(render.midi.unwrap().path)).unwrap())
        .unwrap();
    let layout = ossia_score::build_layout(
        &index,
        &[ossia_score::SvgPage {
            page: render.pages[0].page,
            svg: &svg,
        }],
    )
    .unwrap();
    let playback =
        ossia_score::build_playback(&index, &layout, &midi, ContentHash::of(source.as_bytes()))
            .unwrap();
    assert!(source.contains("]"), "{source}");
    assert!(
        render
            .diagnostics
            .iter()
            .all(|d| !d.message.contains("beam")),
        "{:?}",
        render.diagnostics
    );
    for pitch in [60, 62, 64] {
        assert!(
            playback
                .groups
                .iter()
                .any(|group| group.pitches.contains(&pitch)
                    && !group.element_ids.is_empty()
                    && group.start_seconds.is_some()),
            "{:#?}",
            playback.groups
        );
    }
    assert_eq!(
        playback
            .notes
            .iter()
            .map(|note| note.pitch)
            .collect::<Vec<_>>(),
        [60, 62, 64]
    );
}
