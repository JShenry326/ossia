use super::*;
use std::{fs, path::PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures")
}

fn text(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap()
}

#[test]
fn unreliable_voice_uses_rendered_measure_and_source_staff() {
    let source = r#"
one = { c'4 d'4 | e'4 f'4 | }
two = { s1*1 c'4 | }
\score { \new StaffGroup <<
  \new Staff = "one" \one
  \new Staff = "two" \two
>> \layout {} \midi {} }
"#;
    let first_c = source.find("c'4").unwrap();
    let first_d = source.find("d'4").unwrap();
    let first_e = source.find("e'4").unwrap();
    let first_f = source.find("f'4").unwrap();
    let later_c = source.rfind("c'4").unwrap();
    let head = |id: &str, start: usize, x: f64, y: f64, staff: usize| {
        format!(
            r#"<g data-ossia-kind="NoteHead" data-ossia-id="{id}" data-ossia-staff="{staff}"
                 data-ossia-bounds="{x} {y} {} {}"
                 data-ossia-source="{start}:{}">
                 <rect x="{x}" y="{y}" width="2" height="2"/>
               </g>"#,
            x + 2.,
            y + 2.,
            start + 3
        )
    };
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="10" x2="90" y1="20" y2="20"/><line x1="10" x2="90" y1="21" y2="21"/>
          <line x1="10" x2="90" y1="22" y2="22"/><line x1="10" x2="90" y1="23" y2="23"/>
          <line x1="10" x2="90" y1="24" y2="24"/></g>
          <g><line x1="10" x2="90" y1="40" y2="40"/><line x1="10" x2="90" y1="41" y2="41"/>
          <line x1="10" x2="90" y1="42" y2="42"/><line x1="10" x2="90" y1="43" y2="43"/>
          <line x1="10" x2="90" y1="44" y2="44"/></g>
          {}
          <g data-ossia-kind="BarLine" data-ossia-bounds="9.8 20 10 44"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="49.8 20 50 44"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 44"/>
        </svg>"#,
        [
            head("c1", first_c, 20., 21., 0),
            head("d1", first_d, 35., 19., 0),
            head("e1", first_e, 60., 21., 0),
            head("f1", first_f, 75., 19., 0),
            head("c2", later_c, 65., 41., 3),
        ]
        .concat()
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x00, 0x90, 0x3e, 0x40, 0x83, 0x60,
        0x80, 0x3e, 0x00, 0x87, 0x40, 0x90, 0x3c, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x00, 0x90,
        0x40, 0x40, 0x83, 0x60, 0x80, 0x40, 0x00, 0x00, 0x90, 0x41, 0x40, 0x83, 0x60, 0x80, 0x41,
        0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"unreliable")).unwrap();
    let groups = selection_geometry(&index, &layout)
        .unwrap()
        .iter()
        .flat_map(|page| &page.elements)
        .filter_map(|element| {
            let SelectionTarget::Element { element_id } = &element.region.target else {
                return None;
            };
            playback
                .groups
                .iter()
                .find(|group| group.element_ids.contains(element_id))
        })
        .collect::<Vec<_>>();
    assert!(groups.iter().all(|group| group.pitches.len() == 1));
    let fallback = groups
        .iter()
        .find(|group| group.start_seconds == Some(2.0))
        .unwrap();
    assert_eq!(fallback.pitches, vec![60]);
    assert_eq!(fallback.staff_index, Some(1));
    assert_eq!(fallback.voice.as_deref(), Some("two"));
}

#[test]
fn unreliable_voice_matches_the_nearest_onset_inside_a_measure() {
    let source = r#"
one = { c'4 r4 | c'4 r4 | }
two = { s1*1 r4 c'4 | }
\score { \new Staff <<
  \context Voice = "one" \one
  \context Voice = "two" \two
>> \layout {} \midi {} }
"#;
    let first_c = source.find("c'4").unwrap();
    let second_c = source[first_c + 3..].find("c'4").unwrap() + first_c + 3;
    let third_c = source[second_c + 3..].find("c'4").unwrap() + second_c + 3;
    let head = |id: &str, start: usize, x: f64| {
        format!(
            r#"<g data-ossia-kind="NoteHead" data-ossia-id="{id}" data-ossia-staff="0"
                 data-ossia-bounds="{x} 21 {} 23" data-ossia-source="{start}:{}">
                 <rect x="{x}" y="21" width="2" height="2"/>
               </g>"#,
            x + 2.,
            start + 3
        )
    };
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="10" x2="90" y1="20" y2="20"/><line x1="10" x2="90" y1="21" y2="21"/>
          <line x1="10" x2="90" y1="22" y2="22"/><line x1="10" x2="90" y1="23" y2="23"/>
          <line x1="10" x2="90" y1="24" y2="24"/></g>
          {}
          <g data-ossia-kind="BarLine" data-ossia-bounds="9.8 20 10 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="49.8 20 50 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#,
        [
            head("c1", first_c, 20.),
            head("c2", second_c, 55.),
            head("c3", third_c, 65.),
        ]
        .concat()
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x8b, 0x20, 0x90, 0x3c, 0x40, 0x83,
        0x60, 0x80, 0x3c, 0x00, 0x00, 0x90, 0x3c, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x00, 0xff,
        0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"onset-hint")).unwrap();
    let pages = selection_geometry(&index, &layout).unwrap();
    let group_start = |start: usize| {
        let element_id = pages
            .iter()
            .flat_map(|page| &page.elements)
            .find_map(|element| {
                (element.region.spans.first()?.byte_start == start)
                    .then_some(&element.region.target)
                    .and_then(|target| match target {
                        SelectionTarget::Element { element_id } => Some(element_id),
                        SelectionTarget::Measure { .. } => None,
                    })
            })
            .unwrap();
        playback
            .groups
            .iter()
            .find(|group| group.element_ids.contains(element_id))
            .unwrap()
            .start_seconds
    };
    assert_eq!(group_start(second_c), Some(2.0));
    assert_eq!(group_start(third_c), Some(2.5));
}

#[test]
fn unmapped_midi_notes_are_not_discarded_when_noteheads_are_covered() {
    let source = r#"
upper = { c'1 | }
lower = { c1 | }
chords = \chordmode { c1 | }
\score { <<
  \new ChordNames \chords
  \new Staff = "upper" \upper
  \new Staff = "lower" \lower
>> \layout {} \midi {} }
"#;
    let upper = source.find("c'1").unwrap();
    let lower = source.find("c1").unwrap();
    let head = |id: &str, start: usize, y: f64, staff: usize| {
        format!(
            r#"<g data-ossia-kind="NoteHead" data-ossia-id="{id}" data-ossia-staff="{staff}"
                 data-ossia-bounds="30 {y} 32 {}"
                 data-ossia-source="{start}:{}">
                 <rect x="30" y="{y}" width="2" height="2"/>
               </g>"#,
            y + 2.,
            start + 3
        )
    };
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="10" x2="90" y1="20" y2="20"/><line x1="10" x2="90" y1="21" y2="21"/>
          <line x1="10" x2="90" y1="22" y2="22"/><line x1="10" x2="90" y1="23" y2="23"/>
          <line x1="10" x2="90" y1="24" y2="24"/></g>
          <g><line x1="10" x2="90" y1="40" y2="40"/><line x1="10" x2="90" y1="41" y2="41"/>
          <line x1="10" x2="90" y1="42" y2="42"/><line x1="10" x2="90" y1="43" y2="43"/>
          <line x1="10" x2="90" y1="44" y2="44"/></g>
          {}
          <g data-ossia-kind="BarLine" data-ossia-bounds="9.8 20 10 44"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 44"/>
        </svg>"#,
        [head("upper", upper, 21., 0), head("lower", lower, 41., 1)].concat()
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x30, 0x40, 0x00, 0x90, 0x3c, 0x40, 0x00, 0x90, 0x3e, 0x40, 0x00, 0x90, 0x42,
        0x40, 0x00, 0x90, 0x45, 0x40, 0x8f, 0x00, 0x80, 0x30, 0x00, 0x00, 0x80, 0x3c, 0x00, 0x00,
        0x80, 0x3e, 0x00, 0x00, 0x80, 0x42, 0x00, 0x00, 0x80, 0x45, 0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback =
        build_playback(&index, &layout, &midi, ContentHash::of(b"hidden-chords")).unwrap();
    assert_eq!(
        playback
            .notes
            .iter()
            .map(|note| note.pitch)
            .collect::<Vec<_>>(),
        vec![48, 60, 62, 66, 69]
    );
}

#[test]
fn playback_rejects_geometry_from_another_source() {
    let midi = parse_midi(&fs::read(root().join("rendered/absolute/score.midi")).unwrap()).unwrap();
    let index = build_index("{ c'1 }");
    let layout = build_layout(&index, &[]).unwrap();
    let other = build_index("{ d'1 }");
    let geometry = selection_geometry(&other, &build_layout(&other, &[]).unwrap()).unwrap();
    let error =
        build_playback_with_geometry(&index, &layout, &geometry, &midi, ContentHash::of(b"stale"))
            .unwrap_err();
    assert_eq!(error.code, ossia_types::ErrorCode::StaleSelection);
}

#[test]
fn absolute_fixture_has_playback_groups_and_system_measure_spans() {
    let source = text("rendered/absolute/score.ly");
    let svg = text("rendered/absolute/score.svg");
    let midi = parse_midi(&fs::read(root().join("rendered/absolute/score.midi")).unwrap()).unwrap();
    let index = build_index(&source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback =
        build_playback(&index, &layout, &midi, ContentHash::of(b"playback-test")).unwrap();
    assert_eq!(playback.source_hash, index.source_hash);
    assert_eq!(playback.notes.len(), 3);
    assert!(playback.duration_seconds > 0.0);
    assert!(playback.groups.is_empty());
    assert!(
        playback
            .systems
            .iter()
            .any(|span| span.measure_start == 1 && span.end_seconds > span.start_seconds)
    );
}

#[test]
fn sequential_variables_map_midi_onto_the_engraved_measure_grid() {
    let source = text("rendered/sequential-variables/score.ly");
    let svg = text("rendered/sequential-variables/score.svg");
    let midi =
        parse_midi(&fs::read(root().join("rendered/sequential-variables/score.midi")).unwrap())
            .unwrap();
    let index = build_index(&source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"sequential")).unwrap();
    let written =
        build_excerpt_playback(&index, &layout, &midi, ContentHash::of(b"excerpt")).unwrap();
    assert_eq!(written.notes.len(), 9);
    assert_eq!(written.systems.len(), 9);
    assert!(written.duration_seconds > 8.0);
    let expected = [1, 2, 3, 4, 5, 6, 7, 3, 4, 5, 8, 9];
    assert_eq!(
        playback
            .systems
            .iter()
            .map(|s| s.measure_start)
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(playback.notes.len(), expected.len());
    for (note, bar) in playback.notes.iter().zip(expected) {
        assert_eq!(note.pitch, written.notes[bar as usize - 1].pitch);
    }
}
