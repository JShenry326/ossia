use super::*;

fn accented_line() -> Vec<PerformanceNote> {
    [0, 1, 2]
        .into_iter()
        .flat_map(|i| {
            let start = f64::from(i) * 0.25;
            [(48 + i, 50, 0.11), (72 + i, 80, 0.08)].map(|(pitch, velocity, length)| {
                PerformanceNote {
                    pitch,
                    velocity,
                    start_seconds: start,
                    end_seconds: start + length,
                }
            })
        })
        .collect()
}

#[test]
fn detached_foreground_restores_short_playback_without_shortening_written_notes() {
    let grid = NotationGrid::new(vec![0.0, 1.0], vec![0.0, 2.0]).unwrap();
    let mut input = accented_line();
    input.reverse();
    let (out, changed) = quantize_piano(&grid, &input, &[], false).unwrap();
    assert_eq!(changed, 4);
    let marks: Vec<_> = out
        .notes
        .iter()
        .filter(|n| n.staccato)
        .map(|n| n.pitch)
        .collect();
    assert_eq!(marks, [72, 73]);
    assert_eq!(
        out.notes
            .iter()
            .filter(|n| n.end_tick - n.start_tick == 240)
            .count(),
        4
    );
    let xml = crate::write_musicxml(
        &out.notes,
        &[crate::TimeSignature {
            tick: 0,
            numerator: 3,
            denominator: 8,
        }],
    )
    .unwrap();
    assert_eq!(xml.matches("<staccato/>").count(), 2);
}

#[test]
fn ordinary_short_gates_and_ambiguous_foreground_are_not_marked() {
    let grid = NotationGrid::new(vec![0.0, 1.0], vec![0.0, 2.0]).unwrap();
    let unmarked = |notes: &[PerformanceNote], single_hand| {
        let (out, _) = quantize_piano(&grid, notes, &[], single_hand).unwrap();
        assert!(out.notes.iter().all(|note| !note.staccato));
    };
    let line = accented_line();
    unmarked(&line, true);
    unmarked(&line[..4], false);
    unmarked(&[line[1], line[3], line[5]], false);
    let mut quiet = line.clone();
    quiet[1].velocity = 51;
    unmarked(&quiet, false);
    let mut leap = line.clone();
    leap[3].pitch = 79;
    unmarked(&leap, false);
    let mut longer = line.clone();
    // This release still rounds to a sixteenth but physically exceeds half
    // the interval to the next attack.
    longer[1].end_seconds = 0.17;
    unmarked(&longer, false);
    let mut subdivided = line.clone();
    subdivided.push(PerformanceNote {
        pitch: 55,
        start_seconds: 0.125,
        end_seconds: 0.22,
        velocity: 45,
    });
    unmarked(&subdivided, false);
    let mut collision = line.clone();
    collision.push(line[0]);
    unmarked(&collision, false);
    assert!(
        quantize_notes(&grid, &line)
            .unwrap()
            .notes
            .iter()
            .all(|n| !n.staccato)
    );
}

#[test]
fn pedal_during_either_press_rules_out_the_detached_pair() {
    let grid = NotationGrid::new(vec![0.0, 1.0], vec![0.0, 2.0]).unwrap();
    let pedal = |seconds, value| crate::PerformancePedal {
        seconds,
        value,
        channel: 0,
    };
    for events in [
        [pedal(0.0, 127), pedal(0.02, 0)],
        [pedal(0.27, 64), pedal(0.30, 0)],
    ] {
        let (out, _) = quantize_piano(&grid, &accented_line(), &events, false).unwrap();
        assert!(out.notes.iter().all(|note| !note.staccato));
    }
}

#[test]
fn detached_run_can_be_in_the_lower_staff_on_a_finer_grid() {
    let grid = NotationGrid::new(vec![0.0, 1.0], vec![0.0, 2.0]).unwrap();
    let mut input = accented_line();
    for n in &mut input {
        n.velocity = if n.pitch < 60 { 82 } else { 52 };
        n.start_seconds /= 2.0;
        n.end_seconds /= 2.0;
    }
    // A later fast repeated key requires a finer grid.
    for start_seconds in [1.0, 1.06] {
        input.push(PerformanceNote {
            pitch: 68,
            start_seconds,
            end_seconds: start_seconds + 0.03,
            velocity: 50,
        });
    }
    let (out, _) = quantize_piano(&grid, &input, &[], false).unwrap();
    let marked: Vec<_> = out
        .notes
        .iter()
        .filter(|n| n.staccato)
        .map(|n| (n.pitch, n.end_tick - n.start_tick))
        .collect();
    assert_eq!(marked, [(48, 120), (49, 120)]);
    assert_eq!(out.notes.len(), input.len());
}

#[test]
fn dry_sixteenths_keep_short_releases_without_guessing_staccato() {
    let mut notes = [
        performed(72, 0, 44),
        performed(74, 120, 170),
        performed(76, 240, 352),
    ];
    let out = piano_grid(&notes);
    assert_eq!(
        out.notes.iter().map(|n| n.end_tick).collect::<Vec<_>>(),
        [60, 180, 360]
    );
    assert!(out.notes.iter().all(|n| !n.staccato));

    let grid = NotationGrid::new(vec![0.0, 1.0], vec![0.0, 1.0]).unwrap();
    let pedal = crate::PerformancePedal {
        channel: 0,
        seconds: 0.02,
        value: 127,
    };
    let (held, _) = quantize_piano(&grid, &notes, &[pedal], false).unwrap();
    assert_eq!(held.notes[0].end_tick, 120);
    assert_eq!(held.notes[1].end_tick, 240);
    notes[1].end_seconds = 0.45;
    let isolated = piano_grid(&notes);
    assert_eq!(isolated.notes[0].end_tick, 120);

    let basic = quantize_notes(&grid, &notes[..1]).unwrap();
    assert_eq!(basic.notes[0].end_tick, 120);
}

#[test]
fn short_release_requires_the_entire_chord_and_never_shortens_twice() {
    let mut input: Vec<_> = [0, 120, 240]
        .into_iter()
        .flat_map(|t| [performed(65, t, t + 50), performed(69, t, t + 40)])
        .collect();
    let grid = NotationGrid::new(vec![0.0, 1.0], vec![0.0, 1.0]).unwrap();
    let (short, changes) = quantize_piano(&grid, &input, &[], false).unwrap();
    assert_eq!(changes, 6);
    assert!(short.notes.iter().all(|n| n.end_tick - n.start_tick == 60));
    input[3] = performed(69, 120, 215);
    let (mixed, changes) = quantize_piano(&grid, &input, &[], false).unwrap();
    assert_eq!(changes, 0);
    assert!(mixed.notes.iter().all(|n| n.end_tick - n.start_tick == 120));
}
