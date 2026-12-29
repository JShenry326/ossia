use super::*;

#[test]
fn remote_repetitions_do_not_change_ordinary_chords_or_rests() {
    let mut input = vec![
        performed(60, 42, 196),
        performed(67, 13, 222),
        performed(62, 1004, 1162),
        performed(64, 1481, 1676),
    ];
    let expected = piano_grid(&input);
    input.extend([performed(71, 480, 520), performed(71, 530, 601)]);
    input.reverse();
    let result = piano_grid(&input);
    assert_eq!(result.collisions, 0);
    assert_eq!(&result.notes[..4], &expected.notes);
    assert_eq!(result.notes[4].end_tick, 540);
    assert_eq!(result.notes[5].start_tick, 540);
}

#[test]
fn different_passages_share_precision_with_chord_members_only_locally() {
    let input = [
        performed(61, 0, 50),
        performed(61, 45, 135),
        performed(65, 45, 135),
        performed(68, 948, 975),
        performed(68, 972, 992),
        performed(72, 972, 992),
    ];
    let result = piano_grid(&input);
    assert_eq!(result.collisions, 0);
    assert_eq!(result.notes.len(), input.len());
    let starts: Vec<_> = result.notes.iter().map(|n| n.start_tick).collect();
    assert_eq!(starts, [0, 60, 60, 945, 975, 975]);
    assert!(result.notes.iter().all(|n| n.start_tick < n.end_tick));
}

#[test]
fn fast_steps_and_a_grace_note_keep_distinct_attacks_across_quarters() {
    let input = [
        performed(72, 360, 408),
        performed(74, 420, 478),
        performed(76, 480, 529),
        performed(77, 540, 590),
        performed(79, 600, 720),
        performed(70, 930, 955),
        performed(72, 960, 1438),
    ];
    let result = piano_grid(&input);
    let mut starts: Vec<_> = result.notes.iter().map(|n| n.start_tick).collect();
    starts.sort_unstable();
    assert_eq!(starts, [360, 420, 480, 540, 600, 930, 960]);
}

#[test]
fn piano_reports_unavoidable_collisions_and_preserves_truncated_repeats() {
    let grid = NotationGrid::new(vec![0.0, 1.0], vec![-1.0, 0.0]).unwrap();
    let input = [
        performed(60, 120, 590),
        performed(60, 480, 605),
        performed(60, 531, 600),
        performed(64, 531, 650),
    ];
    let (out, _) = quantize_piano(&grid, &input, &[], false).unwrap();
    assert_eq!(out.clamped_onsets, 1);
    assert_eq!(out.collisions, 1);
    assert_eq!(out.truncated, 1);
    assert_eq!(out.notes.len(), 3);
    assert_eq!(out.notes[0].end_tick, 60);
    assert_eq!(out.notes[1].start_tick, out.notes[2].start_tick);
}

#[test]
fn piano_checks_for_new_collisions_at_each_subdivision() {
    // The middle pair is distinct at 120 ticks but coincident at 60 and 30.
    let input = [
        performed(60, 0, 26),
        performed(60, 43, 80),
        performed(64, 52, 65),
        performed(64, 68, 90),
    ];
    let out = piano_grid(&input);
    assert_eq!(out.collisions, 0);
    assert_eq!(out.notes.len(), 4);
    assert_eq!(out.notes[2].start_tick, 45);
    assert_eq!(out.notes[3].start_tick, 75);
}

#[test]
fn piano_resolution_preserves_repetitions_on_both_sides_of_a_tempo_change() {
    let grid = NotationGrid::new(vec![0.0, 1.0, 1.5], vec![0.0, 1.0, 2.0]).unwrap();
    let mut input = [performed(60, 440, 472), performed(60, 500, 550)];
    input[1].start_seconds = 1.0 + 10.0 / 480.0;
    let (out, _) = quantize_piano(&grid, &input, &[], false).unwrap();
    assert_eq!(out.collisions, 0);
    assert_eq!(out.notes[0].start_tick, 420);
    assert_eq!(out.notes[0].end_tick, 480);
    assert_eq!(out.notes[1].start_tick, 480);
    assert_eq!(out.notes[1].end_tick, 600);
}

#[test]
fn adjacent_quarter_conflicts_never_lose_more_attacks_than_a_uniform_grid() {
    let grid = NotationGrid::new(vec![0.0, 1.0], vec![0.0, 1.0]).unwrap();
    for boundary in [480, 960] {
        for offset in [1, 7, 8, 15, 16, 30, 31, 59, 60, 61] {
            for gap in [1, 8, 15, 30, 60, 120] {
                let start = boundary - offset;
                let input = [
                    performed(60, start, start + 20),
                    performed(60, start + gap, start + gap + 30),
                    performed(65, boundary + 40, boundary + 92),
                    performed(65, boundary + 80, boundary + 118),
                    performed(70, start, start + 20),
                ];
                let out = piano_grid(&input);
                let uniform = quantize_notes(&grid, &input).unwrap();
                assert!(out.collisions <= uniform.collisions);
                assert_eq!(out.notes.len() + out.collisions, input.len());
                assert!(out.notes.iter().all(|n| n.end_tick > n.start_tick));
                assert!(
                    out.notes
                        .windows(2)
                        .all(|w| { w[0].pitch != w[1].pitch || w[0].end_tick <= w[1].start_tick })
                );
                if out.collisions == 0 {
                    assert_eq!(out.notes[0].start_tick, out.notes[4].start_tick);
                }
            }
        }
    }
}
