use super::*;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_starter_scores_identify_solo_instruments() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::new(Duration::from_secs(180));
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    for (source, expected) in [
        (
            include_str!("../../../ossia-backend/resources/starter/bach-bwv1004-05-chaconne.ly"),
            SampleInstrument::Violin,
        ),
        (
            include_str!("../../../ossia-backend/resources/starter/ukulele-minuet-bwv-anh114.ly"),
            SampleInstrument::Ukulele,
        ),
    ] {
        let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
        let assets = work.path().join(format!("assets-{expected:?}"));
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
        let midi =
            ossia_score::parse_midi(&fs::read(assets.join(render.midi.unwrap().path)).unwrap())
                .unwrap();
        let pages = render
            .pages
            .iter()
            .map(|page| {
                (
                    page.page,
                    fs::read_to_string(assets.join(&page.artifact.path)).unwrap(),
                )
            })
            .collect::<Vec<_>>();
        let index = ossia_score::build_index(source);
        let layout = ossia_score::build_layout(
            &index,
            &pages
                .iter()
                .map(|(page, svg)| ossia_score::SvgPage { page: *page, svg })
                .collect::<Vec<_>>(),
        )
        .unwrap();
        let playback =
            ossia_score::build_playback(&index, &layout, &midi, ContentHash::of(source.as_bytes()))
                .unwrap();
        assert!(!playback.notes.is_empty());
        assert!(
            playback
                .notes
                .iter()
                .all(|note| note.instrument == expected),
            "expected {expected:?}, parts: {:?}",
            playback.parts
        );
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_playback_identifies_instruments_and_keeps_unison_parts() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::new(Duration::from_secs(180));
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let source = r#"\version "2.26.0"
    \score { <<
      \new Staff = "partA" \with { instrumentName = "Ukulele" midiInstrument = "acoustic guitar (nylon)" } { c'4 d'4 }
      \new Staff = "partB" \with { instrumentName = "Violin" midiInstrument = "violin" } { c'4 e'4 }
    >> \layout {} \midi {} }"#;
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
    let midi = ossia_score::parse_midi(&fs::read(assets.join(render.midi.unwrap().path)).unwrap())
        .unwrap();
    let pages = render
        .pages
        .iter()
        .map(|page| {
            (
                page.page,
                fs::read_to_string(assets.join(&page.artifact.path)).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    let index = ossia_score::build_index(source);
    let layout = ossia_score::build_layout(
        &index,
        &pages
            .iter()
            .map(|(page, svg)| ossia_score::SvgPage { page: *page, svg })
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let playback =
        ossia_score::build_playback(&index, &layout, &midi, ContentHash::of(source.as_bytes()))
            .unwrap();
    let opening = playback
        .notes
        .iter()
        .filter(|note| note.pitch == 60 && note.start_seconds < 0.01)
        .collect::<Vec<_>>();
    assert_eq!(
        opening.len(),
        2,
        "parts: {:?}, notes: {:?}, MIDI: {:?}",
        playback.parts,
        playback.notes,
        midi.tracks
    );
    assert_ne!(opening[0].part_id, opening[1].part_id);
    assert!(
        opening
            .iter()
            .any(|note| note.instrument == SampleInstrument::Ukulele),
        "{:?}",
        playback.parts
    );
    assert!(
        opening
            .iter()
            .any(|note| note.instrument == SampleInstrument::Violin),
        "{:?}",
        playback.parts
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_notation_and_tab_do_not_double_the_same_performance() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::new(Duration::from_secs(180));
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let source = r#"\version "2.26.0"
      music = { c'4 d'4 e'4 f'4 }
      \score { \new StaffGroup << \new Staff { \music } \new TabStaff { \music } >> \layout {} \midi {} }"#;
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
    let midi = ossia_score::parse_midi(&fs::read(assets.join(render.midi.unwrap().path)).unwrap())
        .unwrap();
    assert_eq!(
        midi.tracks
            .iter()
            .map(|track| track.notes.len())
            .sum::<usize>(),
        8
    );
    let pages = render
        .pages
        .iter()
        .map(|page| {
            (
                page.page,
                fs::read_to_string(assets.join(&page.artifact.path)).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    let index = ossia_score::build_index(source);
    let layout = ossia_score::build_layout(
        &index,
        &pages
            .iter()
            .map(|(page, svg)| ossia_score::SvgPage { page: *page, svg })
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let playback =
        ossia_score::build_playback(&index, &layout, &midi, ContentHash::of(source.as_bytes()))
            .unwrap();
    assert_eq!(playback.notes.len(), 4, "{:?}", playback.notes);
    assert_eq!(playback.parts.len(), 1, "{:?}", playback.parts);
    assert!(
        playback
            .notes
            .iter()
            .all(|note| note.instrument == SampleInstrument::Guitar)
    );
    assert!(
        playback
            .groups
            .iter()
            .all(|group| group.element_ids.len() == 2)
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn chord_names_do_not_contribute_to_midi() {
    let root = PathBuf::from(
        std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").expect("set OSSIA_TEST_LILYPOND_ROOT"),
    );
    let work = tempfile::tempdir().unwrap();
    let engine =
        Engine::verify(&root, &work.path().join("scratch"), &RunContext::default()).unwrap();
    let source = r#"\version "2.26.0"
harmonies = \chordmode { d1 }
\score { <<
  \new ChordNames { \chordmode { c1 } }
  \new ChordNames \harmonies
  \new Staff { c'1 }
>> \layout {} \midi {} }
"#;
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let artifacts = work.path().join("artifacts");
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Midi],
                point_and_click: false,
            },
            &artifacts,
            &RunContext::default(),
        )
        .unwrap();
    assert!(
        render.format_errors.is_empty(),
        "{:?}",
        render.format_errors
    );
    let midi = ossia_score::parse_midi(
        &fs::read(artifacts.join(&render.midi.as_ref().unwrap().path)).unwrap(),
    )
    .unwrap();
    let notes: Vec<_> = midi.tracks.iter().flat_map(|track| &track.notes).collect();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(notes[0].note, 60);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_fifteen_instrument_channels_remain_playable() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::new(Duration::from_secs(180));
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let voices: String = (0..15)
        .map(|i| {
            let instrument = if i % 2 == 0 { "flute" } else { "violin" };
            format!(
                "\\new Staff \\with {{ midiInstrument = \"{instrument}\" }} \\new Voice {{ c'1 }}\n"
            )
        })
        .collect();
    let source = format!(
        "\\version \"2.26.0\"\n\\score {{ <<\n{voices}\n>> \\layout {{ }} \\midi {{ \\context {{ \\Staff \\remove \"Staff_performer\" }} \\context {{ \\Voice \\consists \"Staff_performer\" }} }} }}"
    );
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.into_bytes()).unwrap();
    let result = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Midi],
                point_and_click: true,
            },
            &work.path().join("assets"),
            &context,
        )
        .unwrap();
    assert!(result.midi.is_some(), "{:?}", result.format_errors);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_shared_midi_channel_allows_global_instrument_change() {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::new(Duration::from_secs(180));
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let source = r#"\version "2.26.0"
\score {
\new Staff <<
  \context Voice = "a" { \set Voice.midiInstrument = "acoustic grand" c'4 r4 c'4 }
  \context Voice = "b" { r4 \set Voice.midiInstrument = "violin" e'4 r4 }
>>
\midi {
  \context { \Staff \remove "Staff_performer" }
  \context { \Voice \consists "Staff_performer" }
  \context { \Score midiChannelMapping = #(string->symbol "voice") }
}
}"#;
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let assets = work.path().join("assets");
    let result = engine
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
    let artifact = result
        .midi
        .unwrap_or_else(|| panic!("MIDI should be available: {:?}", result.format_errors));
    let midi = ossia_score::parse_midi(&fs::read(assets.join(artifact.path)).unwrap()).unwrap();
    let notes: Vec<_> = midi
        .tracks
        .iter()
        .flat_map(|track| &track.notes)
        .filter(|note| note.note == 60)
        .collect();
    assert_eq!(notes.len(), 2);
    assert_eq!(
        ossia_score::midi_program_at(&midi, notes[0].channel, notes[0].time),
        Some(0)
    );
    assert_eq!(
        ossia_score::midi_program_at(&midi, notes[1].channel, notes[1].time),
        Some(40)
    );
}
