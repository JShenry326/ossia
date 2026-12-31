use super::*;

fn piano_note(pitch: u8, start_tick: u64, end_tick: u64) -> QuantizedNote {
    QuantizedNote {
        piano_staff: None,
        staccato: false,
        pitch,
        velocity: 80,
        start_tick,
        end_tick,
    }
}

#[test]
fn piano_runs_join_short_gaps_and_overlaps_without_reordering_attacks() {
    let mut notes = [
        piano_note(48, 0, 1440),
        piano_note(60, 480, 600),
        piano_note(62, 240, 600),
        piano_note(64, 0, 120),
        piano_note(65, 720, 840),
    ];
    let mut expected = notes;
    expected[1].end_tick = 720;
    expected[2].end_tick = 480;
    expected[3].end_tick = 240;
    assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 3);
    assert_eq!(notes, expected);
    assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 0);
}

#[test]
fn piano_runs_preserve_fine_grid_articulations() {
    let mut notes = [
        piano_note(72, 0, 60),
        piano_note(72, 120, 180),
        piano_note(74, 240, 330),
        piano_note(76, 360, 480),
    ];
    let original = notes;
    assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 0);
    assert_eq!(notes, original);
}

#[test]
fn named_hand_can_continue_across_middle_c() {
    let mut notes = [
        piano_note(59, 0, 120),
        piano_note(60, 240, 420),
        piano_note(61, 480, 600),
    ];
    let original = notes;
    assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 0);
    assert_eq!(notes, original);
    assert_eq!(simplify_piano_runs(&mut notes, true, &[]), 2);
    assert_eq!(notes.map(|n| n.end_tick), [240, 480, 600]);
}

#[test]
fn piano_runs_require_unambiguous_single_attacks_on_the_same_staff() {
    let run = [
        piano_note(64, 240, 360),
        piano_note(65, 480, 840),
        piano_note(67, 720, 960),
    ];
    for extra in [
        piano_note(60, 0, 1200), // sustained voice
        piano_note(70, 240, 360),
        piano_note(62, 480, 600),
        piano_note(69, 720, 840),
        piano_note(69, 780, 900), // another attack before the overlap ends
    ] {
        let mut notes = [run[0], run[1], run[2], extra];
        let original = notes;
        assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 0);
        assert_eq!(notes, original);
    }
}

#[test]
fn piano_runs_reject_irregular_spacing_long_rests_and_sustained_notes() {
    for (start, middle, last, release) in [
        (0, 240, 600, 120),
        (120, 360, 600, 240),
        (0, 480, 960, 240),
        (0, 240, 480, 480),
        (0, 240, 480, 60),
        (0, 360, 720, 240),
    ] {
        let mut notes = [
            piano_note(60, start, release),
            piano_note(62, middle, last - 120),
            piano_note(64, last, last + 120),
        ];
        let original = notes;
        assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 0);
        assert_eq!(notes, original);
    }
}

#[test]
fn repeated_piano_attacks_write_one_voice_without_internal_rests_or_ties() {
    let mut notes = [
        piano_note(62, 0, 120),
        piano_note(62, 240, 600),
        piano_note(64, 480, 720),
    ];
    assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 2);
    let xml = crate::write_musicxml(
        &notes,
        &[crate::TimeSignature {
            tick: 0,
            numerator: 3,
            denominator: 8,
        }],
    )
    .unwrap();
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let upper: Vec<_> = doc
        .descendants()
        .filter(|n| {
            n.has_tag_name("note")
                && n.children()
                    .any(|c| c.has_tag_name("staff") && c.text() == Some("1"))
        })
        .collect();
    assert_eq!(upper.len(), 3);
    for note in upper {
        assert!(note.children().any(|c| c.has_tag_name("pitch")));
        assert!(
            note.children()
                .any(|c| c.has_tag_name("type") && c.text() == Some("eighth"))
        );
        assert!(
            note.children()
                .any(|c| c.has_tag_name("voice") && c.text() == Some("1"))
        );
        assert!(!note.children().any(|c| c.has_tag_name("tie")));
    }
}

#[test]
fn parallel_chords_share_a_rhythm_without_reordering_the_pitches() {
    let mut notes = [
        piano_note(60, 0, 120),
        piano_note(62, 240, 600),
        piano_note(63, 480, 720),
        piano_note(67, 0, 120),
        piano_note(69, 240, 600),
        piano_note(70, 480, 720),
    ];
    let mut expected = notes;
    for i in [0, 3] {
        expected[i].end_tick = 240;
        expected[i + 1].end_tick = 480;
    }
    assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 4);
    assert_eq!(notes, expected);
    assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 0);
}

#[test]
fn alternating_notes_across_the_staff_split_keep_their_short_values() {
    let mut notes = [
        piano_note(55, 0, 120),
        piano_note(62, 120, 240),
        piano_note(58, 240, 360),
        piano_note(64, 360, 480),
        piano_note(57, 480, 600),
        piano_note(62, 600, 720),
    ];
    let original = notes;
    assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 0);
    assert_eq!(notes, original);
}

#[test]
fn chord_runs_preserve_independent_releases_changes_of_shape_and_leaps() {
    let run = [
        piano_note(64, 0, 120),
        piano_note(68, 0, 120),
        piano_note(65, 240, 360),
        piano_note(69, 240, 360),
        piano_note(67, 480, 600),
        piano_note(71, 480, 600),
    ];
    for (index, changed) in [
        (0, piano_note(64, 0, 240)),
        (3, piano_note(69, 240, 480)),
        (4, piano_note(67, 480, 720)),
        (1, piano_note(67, 0, 120)),
        (2, piano_note(66, 240, 360)),
    ] {
        let mut notes = run;
        notes[index] = changed;
        let original = notes;
        assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 0);
        assert_eq!(notes, original);
    }
    let mut leap = run;
    leap[4].pitch += 5;
    leap[5].pitch += 5;
    assert_eq!(simplify_piano_runs(&mut leap, false, &[]), 0);
}

#[test]
fn an_independent_running_voice_does_not_block_chord_repetitions() {
    let mut notes = [
        piano_note(48, 0, 120),
        piano_note(55, 0, 120),
        piano_note(48, 240, 360),
        piano_note(55, 240, 360),
        piano_note(48, 480, 600),
        piano_note(55, 480, 600),
        piano_note(72, 120, 240),
        piano_note(71, 240, 360),
        piano_note(72, 360, 480),
    ];
    let mut expected = notes;
    for note in &mut expected[..4] {
        note.end_tick += 120;
    }
    assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 4);
    assert_eq!(notes, expected);
}

#[test]
fn short_legato_overlaps_under_a_held_voice_do_not_extend_the_moving_line() {
    let mut notes = [
        piano_note(61, 0, 1440),
        piano_note(78, 0, 360),
        piano_note(76, 240, 600),
        piano_note(78, 480, 720),
        piano_note(74, 720, 1080),
        piano_note(71, 960, 1200),
    ];
    let mut expected = notes;
    expected[1].end_tick = 240;
    expected[2].end_tick = 480;
    expected[4].end_tick = 960;
    assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 3);
    assert_eq!(notes, expected);
}

#[test]
fn held_voice_does_not_justify_filling_rests_or_choosing_between_two_lines() {
    for extra in [
        piano_note(78, 0, 120),
        piano_note(78, 0, 480),
        piano_note(78, 0, 900),
    ] {
        let mut notes = [
            piano_note(61, 0, 1440),
            extra,
            piano_note(76, 240, 600),
            piano_note(78, 480, 720),
        ];
        let original = notes;
        assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 0);
        assert_eq!(notes, original);
    }
    let mut two_lines = [
        piano_note(61, 0, 1440),
        piano_note(72, 0, 360),
        piano_note(78, 0, 360),
        piano_note(76, 240, 600),
        piano_note(78, 480, 720),
    ];
    let original = two_lines;
    assert_eq!(simplify_piano_runs(&mut two_lines, false, &[]), 0);
    assert_eq!(two_lines, original);
}

#[test]
fn a_moving_voice_can_resolve_after_a_previous_voice_releases() {
    let mut notes = [
        piano_note(61, 0, 600),
        piano_note(72, 480, 840),
        piano_note(74, 720, 1080),
        piano_note(76, 960, 1920),
    ];
    assert_eq!(simplify_piano_runs(&mut notes, false, &[]), 2);
    assert_eq!(notes.map(|n| n.end_tick), [600, 720, 960, 1920]);
}
