use super::*;

#[test]
fn chord_noteheads_keep_one_midi_cluster_but_split_audition_groups_by_pitch() {
    let source = "Music = { <c' e'>1 | } \\score { \\new Staff \\Music \\layout {} \\midi {} }";
    let first_start = source.find("c'").unwrap();
    let first_end = first_start + "c'".len();
    let second_start = source.find("e'").unwrap();
    let second_end = second_start + "e'".len();
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="5" x2="90" y1="20" y2="20"/><line x1="5" x2="90" y1="21" y2="21"/>
          <line x1="5" x2="90" y1="22" y2="22"/><line x1="5" x2="90" y1="23" y2="23"/>
          <line x1="5" x2="90" y1="24" y2="24"/></g>
          <g data-ossia-kind="NoteHead" data-ossia-id="a" data-ossia-staff="0"
             data-ossia-bounds="30 21 32 23" data-ossia-source="{first_start}:{first_end}">
            <rect x="30" y="21" width="2" height="2"/>
          </g>
          <g data-ossia-kind="NoteHead" data-ossia-id="b" data-ossia-staff="0"
             data-ossia-bounds="34 18 36 20" data-ossia-source="{second_start}:{second_end}">
            <rect x="34" y="18" width="2" height="2"/>
          </g>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x00, 0x90, 0x40, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x00, 0x80,
        0x40, 0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let key = ContentHash::of(b"chord");
    let geometry = selection_geometry(&index, &layout).unwrap();
    let playback =
        build_playback_with_geometry(&index, &layout, &geometry, &midi, key.clone()).unwrap();
    assert_eq!(
        playback,
        build_playback(&index, &layout, &midi, key).unwrap()
    );
    assert_eq!(playback.groups.len(), 2);
    let mut pitches = playback
        .groups
        .iter()
        .map(|group| {
            assert_eq!(group.element_ids.len(), 1);
            assert_eq!(group.pitches.len(), 1);
            group.pitches[0]
        })
        .collect::<Vec<_>>();
    pitches.sort_unstable();
    assert_eq!(pitches, vec![60, 64]);
    assert_ne!(
        playback.groups[0].element_ids,
        playback.groups[1].element_ids
    );
    assert!(playback.groups.iter().all(|group| {
        group.staff_index == Some(0)
            && group.voice.as_deref() == Some("Music")
            && group.start_seconds == Some(0.0)
            && group.duration_seconds == Some(0.5)
    }));
}

#[test]
fn chord_notehead_fragments_still_split_into_single_pitch_groups() {
    let source = "Music = { <c' e' g'>1 | } \\score { \\new Staff \\Music \\layout {} \\midi {} }";
    let fragment = |token: &str| {
        let start = source.find(token).unwrap() + token.len();
        (start, start + 1)
    };
    let heads = ["c'", "e'", "g'"]
        .into_iter()
        .enumerate()
        .map(|(index, token)| {
            let (start, end) = fragment(token);
            format!(
                r#"<g data-ossia-kind="NoteHead" data-ossia-id="n{index}" data-ossia-staff="0"
                     data-ossia-bounds="30 {} 32 {}" data-ossia-source="{start}:{end}">
                     <rect x="30" y="{}" width="2" height="2"/>
                   </g>"#,
                21 + index,
                23 + index,
                21 + index
            )
        })
        .collect::<String>();
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="10" x2="90" y1="20" y2="20"/><line x1="10" x2="90" y1="21" y2="21"/>
          <line x1="10" x2="90" y1="22" y2="22"/><line x1="10" x2="90" y1="23" y2="23"/>
          <line x1="10" x2="90" y1="24" y2="24"/></g>
          {heads}
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x00, 0x90, 0x40, 0x40, 0x00, 0x90, 0x43, 0x40, 0x83, 0x60, 0x80,
        0x3c, 0x00, 0x00, 0x80, 0x40, 0x00, 0x00, 0x80, 0x43, 0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"fragments")).unwrap();
    assert_eq!(playback.groups.len(), 3);
    let mut pitches = playback
        .groups
        .iter()
        .map(|group| {
            assert_eq!(group.element_ids.len(), 1);
            group.pitches[0]
        })
        .collect::<Vec<_>>();
    pitches.sort_unstable();
    assert_eq!(pitches, vec![60, 64, 67]);
}

#[test]
fn simultaneous_voice_groups_keep_exact_voice_identity() {
    let source = "Music = { << { c'4 r4 } \\\\ { g,2 } >> | } \\score { \\new Staff \\Music \\layout {} \\midi {} }";
    let first_start = source.find("c'").unwrap();
    let first_end = first_start + "c'".len();
    let second_start = source.find("g,").unwrap();
    let second_end = second_start + "g,".len();
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="5" x2="90" y1="20" y2="20"/><line x1="5" x2="90" y1="21" y2="21"/>
          <line x1="5" x2="90" y1="22" y2="22"/><line x1="5" x2="90" y1="23" y2="23"/>
          <line x1="5" x2="90" y1="24" y2="24"/></g>
          <g data-ossia-kind="NoteHead" data-ossia-id="a" data-ossia-staff="0"
             data-ossia-bounds="30 21 32 23" data-ossia-source="{first_start}:{first_end}">
            <rect x="30" y="21" width="2" height="2"/>
          </g>
          <g data-ossia-kind="NoteHead" data-ossia-id="b" data-ossia-staff="0"
             data-ossia-bounds="30 24 32 26" data-ossia-source="{second_start}:{second_end}">
            <rect x="30" y="24" width="2" height="2"/>
          </g>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x00, 0x90, 0x2b, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x83, 0x60,
        0x80, 0x2b, 0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"voices")).unwrap();
    assert_eq!(playback.groups.len(), 2);
    assert!(
        playback
            .groups
            .iter()
            .all(|group| group.staff_index == Some(0))
    );
    let voices = playback
        .groups
        .iter()
        .filter_map(|group| group.voice.as_deref())
        .collect::<Vec<_>>();
    assert!(voices.contains(&"Music[1]"));
    assert!(voices.contains(&"Music[2]"));
}

#[test]
fn note_and_rest_groups_include_silent_periods() {
    let source = "Music = \\absolute { c'4 r4 d'4 r4 | } \\score { \\new Staff \\Music \\layout {} \\midi {} }";
    let first_note = source.find("c'").unwrap();
    let first_note_end = first_note + "c'".len();
    let first_rest = source.find("r4").unwrap();
    let first_rest_end = first_rest + "r4".len();
    let second_note = source.find("d'").unwrap();
    let second_note_end = second_note + "d'".len();
    let second_rest = source[first_rest_end..].find("r4").unwrap() + first_rest_end;
    let second_rest_end = second_rest + "r4".len();
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="5" x2="90" y1="20" y2="20"/><line x1="5" x2="90" y1="21" y2="21"/>
          <line x1="5" x2="90" y1="22" y2="22"/><line x1="5" x2="90" y1="23" y2="23"/>
          <line x1="5" x2="90" y1="24" y2="24"/></g>
          <g data-ossia-kind="NoteHead" data-ossia-id="a" data-ossia-staff="0"
             data-ossia-bounds="20 21 22 23" data-ossia-source="{first_note}:{first_note_end}">
            <rect x="20" y="21" width="2" height="2"/>
          </g>
          <g data-ossia-kind="Rest" data-ossia-id="b" data-ossia-staff="0"
             data-ossia-bounds="35 20 37 22" data-ossia-source="{first_rest}:{first_rest_end}">
            <rect x="35" y="20" width="2" height="2"/>
          </g>
          <g data-ossia-kind="NoteHead" data-ossia-id="c" data-ossia-staff="0"
             data-ossia-bounds="50 21 52 23" data-ossia-source="{second_note}:{second_note_end}">
            <rect x="50" y="21" width="2" height="2"/>
          </g>
          <g data-ossia-kind="Rest" data-ossia-id="d" data-ossia-staff="0"
             data-ossia-bounds="65 20 67 22" data-ossia-source="{second_rest}:{second_rest_end}">
            <rect x="65" y="20" width="2" height="2"/>
          </g>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x83, 0x60, 0x90, 0x3e, 0x40, 0x83,
        0x60, 0x80, 0x3e, 0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"rests")).unwrap();
    assert_eq!(playback.groups.len(), 4);
    let rests = playback
        .groups
        .iter()
        .filter(|group| group.pitches.is_empty())
        .collect::<Vec<_>>();
    assert_eq!(rests.len(), 2);
    assert_eq!(
        rests
            .iter()
            .map(|group| group.start_seconds)
            .collect::<Vec<_>>(),
        vec![Some(0.5), Some(1.5)]
    );
    assert_eq!(
        rests
            .iter()
            .map(|group| group.duration_seconds)
            .collect::<Vec<_>>(),
        vec![Some(0.5), Some(0.5)]
    );
}

#[test]
fn dead_notes_are_silent_groups_and_do_not_reach_the_audio_timeline() {
    let source = "Music = { \\deadNotesOn c'4 \\deadNotesOff d'4 | } \\score { \\new Staff \\Music \\layout {} \\midi {} }";
    let first = source.find("c'").unwrap();
    let second = source.find("d'").unwrap();
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="10" x2="90" y1="20" y2="20"/><line x1="10" x2="90" y1="21" y2="21"/>
          <line x1="10" x2="90" y1="22" y2="22"/><line x1="10" x2="90" y1="23" y2="23"/>
          <line x1="10" x2="90" y1="24" y2="24"/></g>
          <g data-ossia-kind="NoteHead" data-ossia-id="dead" data-ossia-staff="0"
             data-ossia-bounds="20 21 22 23" data-ossia-source="{first}:{}">
            <rect x="20" y="21" width="2" height="2"/>
          </g>
          <g data-ossia-kind="NoteHead" data-ossia-id="live" data-ossia-staff="0"
             data-ossia-bounds="30 21 32 23" data-ossia-source="{second}:{}">
            <rect x="30" y="21" width="2" height="2"/>
          </g>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#,
        first + 2,
        second + 2
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x00, 0x90, 0x3e, 0x40, 0x83, 0x60,
        0x80, 0x3e, 0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"dead")).unwrap();
    assert_eq!(playback.notes.len(), 1);
    assert_eq!(playback.notes[0].pitch, 62);
    assert_eq!(playback.notes[0].start_seconds, 0.5);
    let dead = playback
        .groups
        .iter()
        .find(|group| group.pitches.is_empty())
        .unwrap();
    assert_eq!(dead.start_seconds, Some(0.0));
    assert_eq!(dead.element_ids.len(), 1);
}

#[test]
fn dead_notes_do_not_silence_the_same_pitch_on_another_channel() {
    let source = r#"
one = { \deadNotesOn c'4 \deadNotesOff }
two = { c'4 }
\score { << \new Staff \one \new Staff \two >> \layout {} \midi {} }
"#;
    let dead = source.find("c'4").unwrap();
    let live = source.rfind("c'4").unwrap();
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="10" x2="90" y1="20" y2="20"/><line x1="10" x2="90" y1="21" y2="21"/>
          <line x1="10" x2="90" y1="22" y2="22"/><line x1="10" x2="90" y1="23" y2="23"/>
          <line x1="10" x2="90" y1="24" y2="24"/></g>
          <g><line x1="10" x2="90" y1="30" y2="30"/><line x1="10" x2="90" y1="31" y2="31"/>
          <line x1="10" x2="90" y1="32" y2="32"/><line x1="10" x2="90" y1="33" y2="33"/>
          <line x1="10" x2="90" y1="34" y2="34"/></g>
          <g data-ossia-kind="NoteHead" data-ossia-id="dead" data-ossia-staff="0"
             data-ossia-bounds="30 21 32 23" data-ossia-source="{dead}:{}">
            <rect x="30" y="21" width="2" height="2"/>
          </g>
          <g data-ossia-kind="NoteHead" data-ossia-id="live" data-ossia-staff="1"
             data-ossia-bounds="30 31 32 33" data-ossia-source="{live}:{}">
            <rect x="30" y="31" width="2" height="2"/>
          </g>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 34"/>
        </svg>"#,
        dead + 3,
        live + 3
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x00, 0x91, 0x3c, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x00, 0x81,
        0x3c, 0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"channels")).unwrap();
    assert_eq!(playback.notes.len(), 1);
    assert_eq!(playback.notes[0].pitch, 60);
}

#[test]
fn tied_noteheads_share_the_first_midi_cluster() {
    let source = "Music = { c'4 ~ c'4 | } \\score { \\new Staff \\Music \\layout {} \\midi {} }";
    let first = source.find("c'").unwrap();
    let second = source[first + 2..].find("c'").unwrap() + first + 2;
    let tie_start = source.find('~').unwrap();
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="5" x2="90" y1="20" y2="20"/><line x1="5" x2="90" y1="21" y2="21"/>
          <line x1="5" x2="90" y1="22" y2="22"/><line x1="5" x2="90" y1="23" y2="23"/>
          <line x1="5" x2="90" y1="24" y2="24"/></g>
          <g data-ossia-kind="NoteHead" data-ossia-id="n1" data-ossia-staff="0"
             data-ossia-bounds="30 21 32 23" data-ossia-source="{first}:{}">
            <rect x="30" y="21" width="2" height="2"/>
          </g>
          <g data-ossia-kind="NoteHead" data-ossia-id="n2" data-ossia-staff="0"
             data-ossia-bounds="50 21 52 23" data-ossia-source="{second}:{}">
            <rect x="50" y="21" width="2" height="2"/>
          </g>
          <g data-ossia-kind="Tie" data-ossia-id="tie" data-ossia-owners="n1,n2"
             data-ossia-bounds="32 22 50 24" data-ossia-source="{tie_start}:{}"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#,
        first + 2,
        second + 2,
        tie_start + 1,
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"tie")).unwrap();
    assert_eq!(playback.groups.len(), 1);
    assert_eq!(playback.groups[0].element_ids.len(), 2);
    assert_eq!(playback.groups[0].start_seconds, Some(0.0));
}

#[test]
fn tied_chain_uses_its_earliest_notehead_instead_of_element_order() {
    let source = "Music = \\absolute { c'4 ~  c'8 c'8 r2 | } \\score { \\new Staff \\Music \\layout {} \\midi {} }";
    let token = |text: &str| {
        let start = source.find(text).unwrap();
        (start, start + text.len())
    };
    let first = token("c'4");
    let second = source[first.1..].find("c'8").unwrap() + first.1;
    let later = source[second + 3..].find("c'8").unwrap() + second + 3;
    let tie_start = source.find('~').unwrap();
    let head = |id: &str, start: usize, end: usize, x: f64| {
        format!(
            r#"<g data-ossia-kind="NoteHead" data-ossia-id="{id}" data-ossia-staff="0"
                 data-ossia-bounds="{x} 21 {} 23" data-ossia-source="{start}:{end}">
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
          <g data-ossia-kind="Tie" data-ossia-id="tie" data-ossia-owners="z-first,a-cont"
             data-ossia-bounds="22 22 60 24" data-ossia-source="{tie_start}:{}"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="9.8 20 10 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#,
        [
            head("z-first", first.0, first.1, 20.),
            head("a-cont", second, second + 3, 60.),
            head("b-later", later, later + 3, 70.),
        ]
        .concat(),
        tie_start + 1
    );
    let track = [
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20,
        0x00, 0x90, 0x3c, 0x40, 0x85, 0x50, 0x80, 0x3c, 0x00, 0x00, 0x90, 0x3c, 0x40, 0x81, 0x70,
        0x80, 0x3c, 0x00, 0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback =
        build_playback(&index, &layout, &midi, ContentHash::of(b"tie-earliest")).unwrap();
    assert!(
        playback
            .groups
            .iter()
            .any(|group| group.start_seconds == Some(0.0) && group.element_ids.len() == 2)
    );
    assert!(
        playback
            .groups
            .iter()
            .any(|group| group.start_seconds == Some(0.75) && group.element_ids.len() == 1)
    );
    assert!(
        playback
            .notes
            .iter()
            .any(|note| note.pitch == 60 && note.start_seconds == 0.0)
    );
}
