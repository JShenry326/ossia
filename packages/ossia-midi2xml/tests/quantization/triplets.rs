use super::*;

#[test]
fn measured_triplets_keep_three_distinct_attacks_and_the_next_downbeat() {
    for step in [160, 80, 40] {
        let input = [
            performed(67, 0, step - 5),
            performed(64, step + 3, 2 * step + 5),
            performed(69, 2 * step - 2, 3 * step - 7),
            performed(71, 3 * step, 3 * step + 240),
        ];
        let mut out = piano_grid(&input);
        out.notes.sort_by_key(|n| n.start_tick);
        assert_eq!(out.collisions, 0);
        for (i, n) in out.notes[..3].iter().enumerate() {
            assert_eq!(
                (n.start_tick, n.end_tick),
                (step * i as u64, step * (i as u64 + 1))
            );
            assert!(!n.staccato);
        }
        assert_eq!(out.notes[3].start_tick, step * 3);
    }
}

#[test]
fn triplets_do_not_split_a_synchronous_key_or_hide_a_fast_repeat() {
    let input = [
        performed(70, 0, 145),
        performed(72, 160, 312),
        performed(74, 320, 460),
        performed(48, 160, 960),
    ];
    let out = piano_grid(&input);
    assert_eq!(out.notes[0].start_tick, out.notes[2].start_tick);
    let repeated = [
        performed(70, 0, 120),
        performed(72, 130, 180),
        performed(72, 185, 302),
        performed(74, 320, 470),
        performed(70, 480, 610),
        performed(72, 640, 751),
        performed(74, 800, 934),
    ];
    let out = piano_grid(&repeated);
    assert_eq!(out.notes.len(), repeated.len());
    assert!(
        out.notes
            .windows(2)
            .all(|w| w[0].pitch != w[1].pitch || w[0].end_tick <= w[1].start_tick)
    );
}

#[test]
fn synchronized_triplets_can_move_together_in_both_hands() {
    let input: Vec<_> = [0, 160, 320]
        .into_iter()
        .flat_map(|t| [performed(40, t, t + 150), performed(70, t, t + 150)])
        .collect();
    let out = piano_grid(&input);
    assert_eq!(out.notes.len(), 6);
    for pair in out.notes.as_chunks::<3>().0 {
        assert_eq!(
            pair.iter().map(|n| n.start_tick).collect::<Vec<_>>(),
            [0, 160, 320]
        );
    }
}

#[test]
fn straight_rhythms_incomplete_groups_and_held_voices_keep_binary_boundaries() {
    for notes in [
        vec![
            performed(60, 0, 124),
            performed(62, 121, 333),
            performed(64, 357, 470),
        ],
        vec![
            performed(60, 0, 100),
            performed(62, 121, 199),
            performed(64, 240, 356),
        ],
        vec![performed(60, 0, 168), performed(62, 160, 310)],
        vec![
            performed(60, 0, 468),
            performed(62, 160, 310),
            performed(64, 320, 477),
        ],
        vec![
            performed(60, 0, 160),
            performed(62, 160, 310),
            performed(64, 320, 477),
            performed(65, 410, 512),
        ],
    ] {
        let out = piano_grid(&notes);
        assert_eq!(out.notes.len(), notes.len());
        assert!(
            out.notes
                .iter()
                .all(|n| n.start_tick % 15 == 0 && n.end_tick % 15 == 0)
        );
    }
}

#[test]
fn triplet_phase_follows_the_pickup_and_resets_after_meter_changes() {
    let grid = NotationGrid::new(vec![0.0, 1.0], vec![0.0, 1.0]).unwrap();
    let meter = [
        crate::TimeSignature {
            tick: 0,
            numerator: 2,
            denominator: 4,
        },
        crate::TimeSignature {
            tick: 1200,
            numerator: 3,
            denominator: 8,
        },
    ];
    for (start, allowed) in [
        (0, false),
        (240, true),
        (720, true),
        (1200, true),
        (1680, false),
        (1920, true),
    ] {
        let input = [0, 1, 2].map(|i| performed(72, start + i * 160, start + i * 160 + 150));
        let (out, _) = quantize_piano_performance(&grid, &input, &[], None, &meter, 240).unwrap();
        assert_eq!(
            out.notes.iter().all(|n| n.end_tick - n.start_tick == 160),
            allowed,
            "start {start}"
        );
    }
}

#[test]
fn a_single_detached_pattern_needs_corroboration_from_the_next_triplet() {
    let notes = [0, 1, 2, 3, 4, 5].map(|i| performed(65, i * 160, i * 160 + 60));
    let one = piano_grid(&notes[..3]);
    assert!(one.notes.iter().all(|n| n.end_tick % 15 == 0));
    let repeated = piano_grid(&notes);
    assert!(
        repeated
            .notes
            .iter()
            .all(|n| n.end_tick - n.start_tick == 160)
    );
}

#[test]
fn a_faster_triplet_keeps_its_first_attack_at_a_change_of_subdivision() {
    let out = piano_grid(&[
        performed(77, 0, 480),
        performed(61, 0, 77),
        performed(60, 80, 157),
        performed(59, 160, 237),
        performed(60, 240, 277),
        performed(61, 280, 317),
        performed(62, 320, 357),
    ]);
    let written = written_voices(&out.notes);
    for (staff, length) in [(2, 80), (1, 40)] {
        assert_eq!(
            written
                .iter()
                .filter(|n| n.0 == staff && n.2 == length)
                .count(),
            3
        );
    }
}

#[test]
fn consecutive_triplets_follow_a_shared_phase_and_tempo_drift() {
    for step in [160, 80, 40] {
        for direction in [-1_i64, 1] {
            let input: Vec<_> = (0..9)
                .map(|i| {
                    let shift = direction * (step / 4 - i * step / 40);
                    let t = (480 + i * step + shift) as u64;
                    performed(66 + (i % 3) as u8, t, t + (step * 9 / 10) as u64)
                })
                .collect();
            let mut out = piano_grid(&input);
            out.notes.sort_by_key(|n| n.start_tick);
            for (i, n) in out.notes.iter().enumerate() {
                assert_eq!(
                    (n.start_tick, n.end_tick - n.start_tick),
                    (480 + i as u64 * step as u64, step as u64),
                    "{step} {direction} {i}"
                );
            }
            assert_eq!(written_voices(&out.notes).len(), 9);
        }
    }
}

#[test]
fn repeated_binary_syncopation_and_unrelated_groups_are_not_triplet_evidence() {
    for (starts, expected) in [
        ([0, 120, 360, 480, 600, 840], 0),
        ([40, 160, 400, 520, 640, 880], 0),
        ([0, 120, 240, 480, 600, 720], 0),
        ([0, 160, 320, 480, 600, 840], 3),
        ([40, 200, 360, 1000, 1160, 1320], 0),
    ] {
        let notes = starts.map(|t| performed(70, t, t + 114));
        let out = piano_grid(&notes);
        assert_eq!(out.notes.len(), notes.len());
        assert_eq!(
            out.notes
                .iter()
                .filter(|n| n.end_tick - n.start_tick == 160)
                .count(),
            expected,
            "{starts:?}"
        );
        assert!(
            out.notes
                .iter()
                .filter(|n| n.start_tick >= 480)
                .all(|n| n.end_tick % 15 == 0),
            "{starts:?}"
        );
    }
}

#[test]
fn shifted_triplets_keep_chords_and_a_separate_sustained_voice() {
    let mut input = vec![performed(61, 0, 960)];
    for i in 0..6 {
        let t = 32 + 160 * i;
        input.push(performed(72, t, t + 132));
        input.push(performed(76, t + 3, t + 139));
    }
    let out = piano_grid(&input);
    let written = written_voices(&out.notes);
    assert_eq!(written.iter().filter(|n| n.2 == 160).count(), 12);
    assert!(written.contains(&(1, 1, 960)));
}

#[test]
fn the_release_of_a_quantized_triplet_does_not_block_its_successor() {
    let input: Vec<_> = (0..6)
        .map(|i| performed(64 + i as u8, 38 + 160 * i, 247 + 160 * i))
        .collect();
    let out = piano_grid(&input);
    assert_eq!(
        written_voices(&out.notes)
            .iter()
            .filter(|n| n.2 == 160)
            .count(),
        6
    );
}

#[test]
fn competing_dotted_subdivisions_keep_their_binary_grid() {
    // A repeating 3+2+3 figure is symmetric around a beat, like a
    // triplet, but belongs on an eight-part grid.
    for phase in [0, 15, 30] {
        let input: Vec<_> = [0, 180, 300, 480, 660, 780, 960, 1140, 1260]
            .into_iter()
            .enumerate()
            .map(|(i, x)| performed(72 + (i % 3) as u8, x + phase, x + phase + 130))
            .collect();
        let out = piano_grid(&input);
        assert!(
            out.notes.iter().all(|n| n.end_tick % 15 == 0),
            "{phase} {:?}",
            out.notes
        );
    }
}

#[test]
fn alternating_ornaments_need_consistent_pulse_beyond_a_local_group() {
    for step in [40, 80] {
        let input: Vec<_> = (0..12)
            .map(|i| {
                let t = 480 + i * step;
                let delay = if !(3..=8).contains(&i) {
                    step / 2
                } else {
                    step / 5
                };
                performed(66 + (i % 2) as u8, t + delay, t + delay + step * 3 / 4)
            })
            .collect();
        let out = piano_grid(&input);
        assert!(
            out.notes.iter().all(|n| n.end_tick % 15 == 0),
            "{step} {:?}",
            out.notes
        );
        let regular: Vec<_> = (0..12)
            .map(|i| {
                let t = 480 + i * step + step / 5;
                performed(66 + (i % 2) as u8, t, t + step * 3 / 4)
            })
            .collect();
        let out = piano_grid(&regular);
        assert!(out.notes.iter().all(|n| n.end_tick - n.start_tick == step));
    }
}

#[test]
fn rhythm_competition_is_stable_across_registers_and_performance_tempos() {
    for seconds in [0.375, 0.625, 1.25] {
        let grid = NotationGrid::new(vec![0.0, seconds], vec![0.0, 1.0]).unwrap();
        for pitch in [39, 82] {
            for offsets in [
                [0, 160, 320],
                [0, 180, 300],
                [0, 120, 360],
                [0, 180, 360],
                [0, 120, 300],
            ] {
                let mut notes = Vec::new();
                for i in 0..9 {
                    let t = i / 3 * 480 + offsets[i as usize % 3] + 20;
                    let mut note = performed(pitch + (i % 3) as u8 * 2, t, t + 118);
                    note.start_seconds *= seconds;
                    note.end_seconds *= seconds;
                    notes.push(note);
                }
                let out = quantize_piano(&grid, &notes, &[], false).unwrap().0;
                assert_eq!(out.notes.len(), notes.len());
                if offsets == [0, 160, 320] {
                    assert!(out.notes.iter().all(|n| n.end_tick - n.start_tick == 160));
                } else {
                    assert!(
                        out.notes
                            .iter()
                            .all(|n| n.start_tick % 15 == 0 && n.end_tick % 15 == 0)
                    );
                }
            }
        }
    }
}
