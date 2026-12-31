use super::*;

#[test]
fn a_regular_melody_can_cross_middle_c_in_either_direction() {
    for pitches in [[57, 59, 60, 62, 64], [64, 62, 60, 59, 57]] {
        let mut input: Vec<_> = pitches
            .into_iter()
            .enumerate()
            .map(|(i, pitch)| {
                let start = i as u64 * 240;
                performed(pitch, start, start + 322)
            })
            .collect();
        input.reverse();
        let out = piano_grid(&input);
        for n in &out.notes {
            if n.start_tick < 960 {
                assert_eq!(n.end_tick - n.start_tick, 240);
            }
        }
        let written = written_voices(&out.notes);
        assert!(
            written
                .iter()
                .all(|&(staff, voice, _)| (staff, voice) == (written[0].0, written[0].1))
        );
    }
}

#[test]
fn triplets_continue_across_middle_c_beside_an_independent_bass() {
    let out = piano_grid(&[
        performed(40, 0, 940),
        performed(58, 0, 152),
        performed(60, 160, 311),
        performed(62, 320, 480),
        performed(64, 480, 641),
        performed(60, 640, 799),
        performed(59, 800, 960),
    ]);
    assert_eq!(out.notes[0].end_tick, 960);
    assert_eq!(out.notes.len(), 7);
    let written = written_voices(&out.notes);
    assert_eq!(
        written
            .iter()
            .filter(|&&(staff, _, len)| staff == 1 && len == 160)
            .count(),
        6
    );
    assert!(written.contains(&(2, 101, 960)));
}

#[test]
fn same_staff_triplet_keeps_the_independent_sustained_voice() {
    let out = piano_grid(&[
        performed(62, 0, 950),
        performed(72, 0, 144),
        performed(74, 160, 309),
        performed(76, 320, 465),
    ]);
    assert_eq!(out.notes[0].end_tick, 960);
    let written = written_voices(&out.notes);
    assert!(written.iter().all(|&(staff, _, _)| staff == 1));
    let long = written.iter().find(|n| n.2 == 960).unwrap();
    assert_eq!(
        written
            .iter()
            .filter(|n| n.2 == 160 && n.1 != long.1)
            .count(),
        3
    );
}

#[test]
fn parallel_parts_keep_separate_rhythms_when_only_one_crosses_middle_c() {
    let mut input = Vec::new();
    for (i, pitch) in [57, 59, 60, 62, 64].into_iter().enumerate() {
        let start = i as u64 * 240;
        input.push(performed(pitch, start, start + 321));
        input.push(performed(76 + i as u8, start, start + 212));
    }
    let out = piano_grid(&input);
    let written = written_voices(&out.notes);
    assert_eq!(written.iter().filter(|n| n.0 == 2).count(), 5);
    assert_eq!(written.iter().filter(|n| n.0 == 1).count(), 5);
    assert!(
        out.notes
            .iter()
            .filter(|n| n.start_tick < 960)
            .all(|n| n.end_tick - n.start_tick == 240)
    );
}

#[test]
fn a_prior_held_voice_must_span_the_whole_triplet() {
    for (release, allowed) in [(720, false), (960, true), (1440, true)] {
        let out = piano_grid(&[
            performed(62, 0, release),
            performed(70, 480, 630),
            performed(72, 640, 790),
            performed(74, 800, 950),
        ]);
        assert_eq!(out.notes[0].end_tick, release);
        let written = written_voices(&out.notes);
        assert_eq!(
            written.iter().filter(|n| n.2 == 160).count(),
            if allowed { 3 } else { 0 }
        );
    }
}

#[test]
fn a_partial_chord_cannot_be_retried_as_a_triplet() {
    let out = piano_grid(&[
        performed(61, 0, 1440),
        performed(65, 480, 840),
        performed(72, 487, 627),
        performed(74, 640, 790),
        performed(76, 800, 950),
    ]);
    assert_eq!(out.notes.len(), 5);
    assert!(written_voices(&out.notes).iter().all(|n| n.2 != 160));
}

#[test]
fn rests_leaps_and_ambiguous_chords_break_the_cross_staff_path() {
    for input in [
        vec![
            performed(55, 0, 228),
            performed(62, 240, 472),
            performed(55, 480, 706),
        ],
        vec![
            performed(58, 0, 222),
            performed(59, 240, 462),
            performed(60, 960, 1190),
        ],
        vec![
            performed(59, 0, 224),
            performed(58, 240, 464),
            performed(60, 240, 464),
            performed(61, 480, 694),
        ],
        vec![performed(59, 0, 228), performed(60, 240, 459)],
    ] {
        let out = piano_grid(&input);
        assert!(
            out.notes
                .iter()
                .all(|n| n.staff_index() == u8::from(n.pitch < 60))
        );
    }
}

#[test]
fn a_named_lower_hand_keeps_its_triplet_even_when_all_pitches_are_high() {
    let grid = NotationGrid::new(vec![0.0, 1.0], vec![0.0, 1.0]).unwrap();
    let input = [
        performed(64, 0, 150),
        performed(66, 160, 310),
        performed(68, 320, 470),
    ];
    let meter = [crate::TimeSignature {
        tick: 0,
        numerator: 4,
        denominator: 4,
    }];
    let (out, _) = quantize_piano_performance(&grid, &input, &[], Some(1), &meter, 0).unwrap();
    assert_eq!(written_voices(&out.notes), vec![(2, 101, 160); 3]);
    assert!(quantize_piano_performance(&grid, &input, &[], Some(2), &meter, 0).is_err());
}

#[test]
fn a_longer_sustain_does_not_hide_an_overlap_with_the_running_part() {
    let out = piano_grid(&[
        performed(60, 0, 1440),
        performed(70, 240, 600),
        performed(72, 480, 630),
        performed(74, 640, 790),
        performed(76, 800, 950),
    ]);
    assert!(written_voices(&out.notes).iter().all(|n| n.2 != 160));
}

#[test]
fn a_crossing_path_survives_intervening_bass_attacks() {
    let mut notes = Vec::new();
    for (i, pitch) in [57, 59, 60, 62, 64].into_iter().enumerate() {
        let t = i as u64 * 240;
        notes.push(performed(pitch, t, t + 281));
        notes.push(performed(38 + (i % 2) as u8, t + 120, t + 329));
    }
    let out = piano_grid(&notes);
    assert_eq!(out.notes.len(), 10);
    assert!(
        out.notes
            .iter()
            .all(|n| n.staff_index() == u8::from(n.pitch < 50))
    );
    assert_eq!(
        written_voices(&out.notes)
            .iter()
            .filter(|n| n.0 == 1)
            .count(),
        5
    );
}

#[test]
fn interleaved_lines_on_one_staff_keep_their_own_pulses() {
    let mut notes = Vec::new();
    for (i, pitch) in [76, 77, 79, 81, 79].into_iter().enumerate() {
        let t = i as u64 * 240;
        notes.push(performed(pitch, t, t + 319));
        notes.push(performed(60 + (i % 2) as u8, t + 120, t + 360));
    }
    let out = piano_grid(&notes);
    assert_eq!(out.notes.len(), 10);
    for n in &out.notes {
        if n.start_tick < 960 {
            assert_eq!(n.end_tick - n.start_tick, 240, "{n:?}");
        }
    }
}

#[test]
fn a_short_gap_or_an_inner_voice_cannot_bridge_distant_attacks() {
    for other in [40, 58] {
        let mut notes = Vec::new();
        for (i, pitch) in [57, 59, 60, 62, 64].into_iter().enumerate() {
            let t = i as u64 * 240;
            notes.push(performed(pitch, t, t + 99));
            notes.push(performed(other, t + 120, t + 215));
        }
        let out = piano_grid(&notes);
        assert!(out.notes.iter().all(|n| n.end_tick - n.start_tick == 120));
    }
}

#[test]
fn a_running_line_stays_in_its_voice_after_another_voice_stops() {
    let out = piano_grid(&[
        performed(60, 0, 239),
        performed(74, 120, 360),
        performed(76, 360, 600),
        performed(78, 600, 840),
    ]);
    let written = written_voices(&out.notes);
    assert_eq!(written.iter().filter(|n| n.1 == 2 && n.2 == 240).count(), 3);
}

#[test]
fn a_vetoed_chord_keeps_its_release_guard_for_the_following_group() {
    let mut input: Vec<_> = (0..6)
        .map(|i| performed(64 + i as u8, 38 + 160 * i, 247 + 160 * i))
        .collect();
    // The opposite hand shares an inner attack of the first group.
    // Moving it alone would split that chord, and its unadjusted last
    // key still overlaps the second group.
    input.push(performed(40, 198, 450));
    let out = piano_grid(&input);
    assert_eq!(out.notes.len(), input.len());
    assert!(out.notes.iter().all(|n| n.end_tick.is_multiple_of(15)));
}

#[test]
fn a_line_can_span_several_remote_attacks_but_not_a_nearby_competitor() {
    for inner in [41, 59] {
        let mut input = Vec::new();
        for (i, pitch) in [57, 59, 60, 62, 64].into_iter().enumerate() {
            let t = i as u64 * 480;
            input.push(performed(pitch, t, t + 470));
            input.push(performed(40, t + 120, t + 200));
            input.push(performed(inner, t + 240, t + 315));
            input.push(performed(43, t + 360, t + 440));
        }
        let out = piano_grid(&input);
        let first = out.notes.iter().find(|n| n.pitch == 57).unwrap();
        assert_eq!(first.staff_index(), u8::from(inner == 59));
    }
}

#[test]
fn a_phrase_can_change_pulse_while_crossing_the_split() {
    for ascending in [true, false] {
        let mut notes = Vec::new();
        for (i, t) in [0, 240, 480, 720, 1200, 1680, 2160].into_iter().enumerate() {
            let pitch = if ascending {
                55 + i as u8 * 2
            } else {
                65 - i as u8 * 2
            };
            let step = if i < 3 { 240 } else { 480 };
            notes.push(performed(pitch, t, t + step - 14));
        }
        let out = piano_grid(&notes);
        assert!(
            out.notes
                .iter()
                .all(|n| n.staff_index() == out.notes[0].staff_index())
        );
    }
}

#[test]
fn sustained_half_note_line_can_continue_across_multiple_beats_of_accompaniment() {
    let mut input = Vec::new();
    for (i, pitch) in [57, 59, 60, 62, 64].into_iter().enumerate() {
        let start = i as u64 * 960;
        input.push(performed(pitch, start, start + 938));
        for t in [120, 360, 600, 840] {
            input.push(performed(42, start + t, start + t + 135));
        }
    }
    let out = piano_grid(&input);
    assert!(
        out.notes
            .iter()
            .all(|n| n.staff_index() == u8::from(n.pitch == 42))
    );
}

#[test]
fn repeated_outer_voice_anchors_follow_a_phrase_across_detached_notes() {
    // Same two independent lines, but the upper one changes rhythm
    // and articulation twice while crossing middle C.
    let mut input = Vec::new();
    for (t, pitch, gate) in [
        (0, 62, 210),
        (240, 60, 57),
        (480, 59, 390),
        (960, 57, 72),
        (1200, 59, 184),
        (1440, 61, 400),
    ] {
        input.push(performed(pitch, t, t + gate));
        input.push(performed(37, t, t + 210));
    }
    let out = piano_grid(&input);
    assert!(
        out.notes
            .iter()
            .all(|n| n.staff_index() == u8::from(n.pitch == 37))
    );
}

#[test]
fn an_unanchored_half_note_gap_does_not_join_two_hands() {
    let out = piano_grid(&[
        performed(57, 0, 460),
        performed(59, 960, 1400),
        performed(61, 1920, 2360),
        performed(63, 2880, 3320),
        performed(65, 3840, 4320),
    ]);
    assert!(
        out.notes
            .iter()
            .all(|n| n.staff_index() == u8::from(n.pitch < 60))
    );
}

#[test]
fn changing_outer_voice_does_not_erase_a_completed_phrase() {
    let mut notes = Vec::new();
    for (i, pitch) in [62, 60, 58, 59, 57, 58].into_iter().enumerate() {
        let t = i as u64 * 240;
        notes.push(performed(pitch, t, t + 50));
        notes.push(performed(if i < 5 { 40 } else { 78 }, t, t + 120));
    }
    let out = piano_grid(&notes);
    let mut line: Vec<_> = out
        .notes
        .iter()
        .filter(|n| (57..=62).contains(&n.pitch))
        .collect();
    line.sort_by_key(|n| n.start_tick);
    assert_eq!(line.len(), 6);
    assert_eq!(
        line.iter().map(|n| n.staff_index()).collect::<Vec<_>>(),
        [0, 0, 0, 0, 0, 1]
    );
}
