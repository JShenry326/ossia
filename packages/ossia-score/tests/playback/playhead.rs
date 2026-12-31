use super::*;

#[test]
fn tablature_playhead_and_fallback_timing_start_at_the_first_note() {
    let source = "music = { c'4 d'4 e'4 f'4 | g'4 a'4 b'4 c''4 | } \\score { \\new TabStaff \\music \\layout {} \\midi {} }";
    let head = |id: &str, x: f64| {
        format!(
            r#"<g data-ossia-kind="TabNoteHead" data-ossia-id="{id}" data-ossia-staff="0"
                 data-ossia-bounds="{x} 21 {} 23" data-ossia-source="0:1">
                 <rect x="{x}" y="21" width="2" height="2"/>
               </g>"#,
            x + 2.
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
            ("n1", 30.),
            ("n2", 34.),
            ("n3", 38.),
            ("n4", 42.),
            ("n5", 52.),
            ("n6", 58.),
            ("n7", 64.),
            ("n8", 70.),
        ]
        .into_iter()
        .map(|(id, x)| head(id, x))
        .collect::<String>()
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x00, 0x90, 0x3e, 0x40, 0x83, 0x60,
        0x80, 0x3e, 0x00, 0x00, 0x90, 0x40, 0x40, 0x83, 0x60, 0x80, 0x40, 0x00, 0x00, 0x90, 0x41,
        0x40, 0x83, 0x60, 0x80, 0x41, 0x00, 0x00, 0x90, 0x43, 0x40, 0x83, 0x60, 0x80, 0x43, 0x00,
        0x00, 0x90, 0x45, 0x40, 0x83, 0x60, 0x80, 0x45, 0x00, 0x00, 0x90, 0x47, 0x40, 0x83, 0x60,
        0x80, 0x47, 0x00, 0x00, 0x90, 0x48, 0x40, 0x83, 0x60, 0x80, 0x48, 0x00, 0x00, 0xff, 0x2f,
        0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"tab-start")).unwrap();
    assert_eq!(playback.systems[0].x0, 31.0);
    assert_eq!(playback.systems[1].x0, 53.0);
    let first = playback.groups.first().unwrap();
    assert_eq!(first.pitches, [60]);
    assert_eq!(first.start_seconds, Some(0.0));
}

#[test]
fn complete_implicit_final_measure_emits_playhead_groups_and_spans() {
    let source = "music = { \\time 4/4 c'4 d'4 e'4 f'4 | g'4 a'4 b'4 c''4 } \\score { \\new Staff \\music \\layout {} \\midi {} }";
    let playback = two_bar_playback(source, &[0, 1]);
    assert_eq!(playback.groups.len(), 8);
    assert_eq!(playback.systems.len(), 2);
    assert_eq!(playback.groups[0].start_seconds, Some(0.0));
}

#[test]
fn incomplete_measure_index_keeps_playhead_spans_on_the_performance_timeline() {
    let source = r#"music = { \partial 4 c'4 | d'4 e'4 f'4 } \score { \new Staff \music \layout {} \midi {} }"#;
    let head = |id: &str, source_offset: usize, x: f64| {
        format!(
            r#"<g data-ossia-kind="NoteHead" data-ossia-id="{id}" data-ossia-staff="0"
                 data-ossia-bounds="{x} 21 {} 23" data-ossia-source="{source_offset}:{}">
                 <rect x="{x}" y="21" width="2" height="2"/>
               </g>"#,
            x + 2.,
            source_offset + 1
        )
    };
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="10" x2="90" y1="20" y2="20"/><line x1="10" x2="90" y1="21" y2="21"/>
          <line x1="10" x2="90" y1="22" y2="22"/><line x1="10" x2="90" y1="23" y2="23"/>
          <line x1="10" x2="90" y1="24" y2="24"/></g>
          {}
          <g data-ossia-kind="BarLine" data-ossia-bounds="9.8 20 10 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="34.8 20 35 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="59.8 20 60 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#,
        [
            head("a", source.find("c'4").unwrap(), 20.),
            head("b", source.find("d'4").unwrap(), 50.),
            head("c", source.find("f'4").unwrap(), 75.),
        ]
        .concat()
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x8f, 0x00, 0x80, 0x3c, 0x00, 0x00, 0x90, 0x3e, 0x40, 0x8f, 0x00,
        0x80, 0x3e, 0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    assert!(index.measure_count().is_err());
    assert_eq!(layout.columns.len(), 3);
    assert!(
        layout
            .columns
            .iter()
            .all(|column| column.measure_start.is_none())
    );
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"partial")).unwrap();
    assert_eq!(playback.systems.len(), layout.columns.len());
    assert_eq!(playback.systems[0].start_seconds, 0.0);
    assert_eq!(playback.systems.last().unwrap().end_seconds, 4.0);
    assert!(
        playback
            .systems
            .windows(2)
            .all(|pair| pair[0].end_seconds == pair[1].start_seconds)
    );
    assert!(
        playback
            .systems
            .iter()
            .all(|span| span.end_seconds > span.start_seconds)
    );
    assert!(playback.notes.iter().all(|note| {
        playback.groups.iter().any(|group| {
            group.pitches.contains(&note.pitch)
                && group
                    .start_seconds
                    .is_some_and(|start| (start - note.start_seconds).abs() <= 0.001)
        })
    }));
}

#[test]
fn unmeasured_layout_keeps_midi_onsets_without_a_visual_notehead() {
    let source =
        r#"music = { \partial 4 c'4 | d'4 } \score { \new Staff \music \layout {} \midi {} }"#;
    let start = source.find("c'4").unwrap();
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="10" x2="90" y1="20" y2="20"/><line x1="10" x2="90" y1="21" y2="21"/>
          <line x1="10" x2="90" y1="22" y2="22"/><line x1="10" x2="90" y1="23" y2="23"/>
          <line x1="10" x2="90" y1="24" y2="24"/></g>
          <g data-ossia-kind="NoteHead" data-ossia-id="only" data-ossia-staff="0"
             data-ossia-bounds="20 21 22 23" data-ossia-source="{start}:{}">
            <rect x="20" y="21" width="2" height="2"/>
          </g>
          <g data-ossia-kind="BarLine" data-ossia-bounds="9.8 20 10 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="49.8 20 50 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#,
        start + 3
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x87, 0x40, 0x80, 0x3c, 0x00, 0x00, 0x90, 0x3e, 0x40, 0x87, 0x40,
        0x80, 0x3e, 0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"barest")).unwrap();
    assert_eq!(playback.notes.len(), 2);
    assert!(
        playback
            .groups
            .iter()
            .any(|group| group.element_ids.is_empty())
    );
    assert!(playback.notes.iter().all(|note| {
        playback.groups.iter().any(|group| {
            group.pitches.contains(&note.pitch)
                && group
                    .start_seconds
                    .is_some_and(|start| (start - note.start_seconds).abs() <= 0.001)
        })
    }));
}

#[test]
fn unmeasured_layout_maps_each_visual_onset_to_its_midi_time() {
    let source = r#"music = { \partial 4 c'4 | d'4 e'4 f'4 } \score { \new Staff \music \layout {} \midi {} }"#;
    let tokens = ["c'4", "d'4", "e'4", "f'4"];
    let heads = tokens
        .iter()
        .enumerate()
        .map(|(index, token)| {
            let start = source.find(token).unwrap();
            let x = 20. + index as f64 * 18.;
            format!(
                r#"<g data-ossia-kind="NoteHead" data-ossia-id="{index}" data-ossia-staff="0"
                     data-ossia-bounds="{x} 21 {} 23" data-ossia-source="{start}:{}">
                     <rect x="{x}" y="21" width="2" height="2"/>
                   </g>"#,
                x + 2.,
                start + token.len()
            )
        })
        .collect::<String>();
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="10" x2="90" y1="20" y2="20"/><line x1="10" x2="90" y1="21" y2="21"/>
          <line x1="10" x2="90" y1="22" y2="22"/><line x1="10" x2="90" y1="23" y2="23"/>
          <line x1="10" x2="90" y1="24" y2="24"/></g>
          {heads}
          <g data-ossia-kind="BarLine" data-ossia-bounds="9.8 20 10 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="39.8 20 40 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="69.8 20 70 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#
    );
    let mut track = vec![
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
    ];
    for pitch in [60, 62, 64, 65] {
        track.extend([0x00, 0x90, pitch, 0x40, 0x87, 0x40, 0x80, pitch, 0x00]);
    }
    track.extend([0x00, 0xff, 0x2f, 0x00]);
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"onsets")).unwrap();
    for seconds in [0.0, 1.0, 2.0, 3.0] {
        let group = playback
            .groups
            .iter()
            .find(|group| group.start_seconds == Some(seconds) && !group.element_ids.is_empty())
            .unwrap();
        assert_eq!(group.element_ids.len(), 1);
    }
}

#[test]
fn property_commands_do_not_discard_tablature_playhead_spans() {
    let source = "music = { \\omit Staff.Clef \\temporary \\override Staff.Stem.transparent = ##t \\unset Staff.Stem.transparent \\once \\override Staff.BarLine.thick-thickness = #2 c'4 d'4 e'4 f'4 | } \\score { \\new TabStaff \\music \\layout {} \\midi {} }";
    let head = |id: &str, x: f64, token: &str| {
        let start = source.find(token).unwrap();
        format!(
            r#"<g data-ossia-kind="TabNoteHead" data-ossia-id="{id}" data-ossia-staff="0"
                 data-ossia-bounds="{x} 21 {} 23"
                 data-ossia-source="{start}:{}">
                 <rect x="{x}" y="21" width="2" height="2"/>
               </g>"#,
            x + 2.,
            start + token.len()
        )
    };
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="10" x2="90" y1="20" y2="20"/><line x1="10" x2="90" y1="21" y2="21"/>
          <line x1="10" x2="90" y1="22" y2="22"/><line x1="10" x2="90" y1="23" y2="23"/>
          <line x1="10" x2="90" y1="24" y2="24"/></g>
          {}
          <g data-ossia-kind="BarLine" data-ossia-bounds="9.8 20 10 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#,
        [
            ("n1", 30., "c'4"),
            ("n2", 40., "d'4"),
            ("n3", 50., "e'4"),
            ("n4", 60., "f'4"),
        ]
        .into_iter()
        .map(|(id, x, token)| head(id, x, token))
        .collect::<String>()
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x00, 0x90, 0x3e, 0x40, 0x83, 0x60,
        0x80, 0x3e, 0x00, 0x00, 0x90, 0x40, 0x40, 0x83, 0x60, 0x80, 0x40, 0x00, 0x00, 0x90, 0x41,
        0x40, 0x83, 0x60, 0x80, 0x41, 0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback =
        build_playback(&index, &layout, &midi, ContentHash::of(b"tab-properties")).unwrap();
    assert_eq!(playback.systems.len(), 1);
    assert_eq!(playback.groups.len(), 4);
    assert_eq!(playback.groups[0].element_ids.len(), 1);
    assert_eq!(playback.groups[0].pitches, vec![60]);
    assert_eq!(playback.groups[0].start_seconds, Some(0.0));
}

#[test]
fn fretboard_grid_systems_do_not_emit_playhead_spans() {
    let source = "music = { c'4 d'4 e'4 f'4 | g'4 a'4 b'4 c''4 | } \\score { \\new TabStaff \\music \\layout {} \\midi {} }";
    let head = |id: &str, x: f64, token: &str| {
        let start = source.find(token).unwrap();
        format!(
            r#"<g data-ossia-kind="TabNoteHead" data-ossia-id="{id}" data-ossia-staff="0"
                 data-ossia-bounds="{x} 21 {} 23"
                 data-ossia-source="{start}:{}">
                 <rect x="{x}" y="21" width="2" height="2"/>
               </g>"#,
            x + 2.,
            start + token.len()
        )
    };
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="30" x2="36" y1="5" y2="5"/><line x1="30" x2="36" y1="6" y2="6"/>
          <line x1="30" x2="36" y1="7" y2="7"/><line x1="30" x2="36" y1="8" y2="8"/>
          <line x1="30" x2="36" y1="9" y2="9"/></g>
          <rect x="29.8" y="5" width=".1" height="4"/>
          <rect x="32.8" y="5" width=".1" height="4"/>
          <rect x="35.8" y="5" width=".1" height="4"/>
          <g><line x1="10" x2="90" y1="20" y2="20"/><line x1="10" x2="90" y1="21" y2="21"/>
          <line x1="10" x2="90" y1="22" y2="22"/><line x1="10" x2="90" y1="23" y2="23"/>
          <line x1="10" x2="90" y1="24" y2="24"/></g>
          {}
          <g data-ossia-kind="BarLine" data-ossia-bounds="9.8 20 10 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="49.8 20 50 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#,
        [
            ("n1", 20., "c'4"),
            ("n2", 26., "d'4"),
            ("n3", 32., "e'4"),
            ("n4", 38., "f'4"),
            ("n5", 54., "g'4"),
            ("n6", 60., "a'4"),
            ("n7", 66., "b'4"),
            ("n8", 72., "c''4"),
        ]
        .into_iter()
        .map(|(id, x, token)| head(id, x, token))
        .collect::<String>()
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x00, 0x90, 0x3e, 0x40, 0x83, 0x60,
        0x80, 0x3e, 0x00, 0x00, 0x90, 0x40, 0x40, 0x83, 0x60, 0x80, 0x40, 0x00, 0x00, 0x90, 0x41,
        0x40, 0x83, 0x60, 0x80, 0x41, 0x00, 0x00, 0x90, 0x43, 0x40, 0x83, 0x60, 0x80, 0x43, 0x00,
        0x00, 0x90, 0x45, 0x40, 0x83, 0x60, 0x80, 0x45, 0x00, 0x00, 0x90, 0x47, 0x40, 0x83, 0x60,
        0x80, 0x47, 0x00, 0x00, 0x90, 0x48, 0x40, 0x83, 0x60, 0x80, 0x48, 0x00, 0x00, 0xff, 0x2f,
        0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    assert_eq!(layout.pages[0].systems.len(), 1, "{layout:?}");
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"grid")).unwrap();
    assert_eq!(playback.systems.len(), 2);
    assert!(
        playback
            .systems
            .iter()
            .all(|span| span.y0 > 15.0 && span.y1 < 30.0)
    );
}
