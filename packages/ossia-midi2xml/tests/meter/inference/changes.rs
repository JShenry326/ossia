use super::*;

#[test]
fn recurring_bass_accents_can_change_grouping_without_a_texture_break() {
    for (first, middle) in [(3, 4), (4, 3), (3, 2)] {
        let mut marks = vec![];
        let mut n = 1;
        for count in [first, middle, first] {
            for _ in 0..10 {
                marks.push(n);
                n += count;
            }
        }
        marks.push(n);
        let times: Vec<_> = (0..=n).map(|i| (i * 24 + i / 4) as f64 / 50.0).collect();
        let mut view = vec![[-5.0; 2]; times.len() * 26];
        let mut notes = vec![];
        for (i, &t) in times.iter().enumerate() {
            let bar = marks.contains(&i);
            view[i * 24 + i / 4] = [5., if bar { 3. } else { -4. }];
            notes.push(PerformanceNote {
                pitch: if bar { 40 + (i % 6) as u8 } else { 68 },
                velocity: if bar { 91 } else { 70 },
                start_seconds: t,
                end_seconds: t + 0.2,
            });
        }
        let track = PulseTrack {
            beats: times.clone(),
            downbeats: marks.iter().map(|&i| times[i]).collect(),
        };
        let candidates = PulseCandidates {
            adaptive: track.clone(),
            meter: track.clone(),
            guarded: track,
        };
        let grid = infer_meter_grid(&candidates, &notes, &vec![view; 7]).unwrap();
        let changes: Vec<_> = grid
            .signatures
            .iter()
            .map(|s| (s.tick, s.numerator as usize))
            .collect();
        assert_eq!(
            changes,
            [
                (0, first),
                (marks[10] as u64 * 480, middle),
                (marks[20] as u64 * 480, first)
            ]
        );
        assert_eq!(grid.pickup_quarters, 1.);
    }
}

#[test]
fn a_missing_interior_pulse_before_a_change_does_not_move_the_pickup() {
    let beats: Vec<_> = (0..=101).map(|i| 0.2 + 0.48 * i as f64).collect();
    let mut marks: Vec<_> = (1..49).step_by(4).collect();
    marks.extend((49..=101).step_by(3));
    let mut view = vec![[-5.; 2]; beats.len() * 25];
    let mut notes = vec![];
    for (i, &t) in beats.iter().enumerate() {
        let bar = marks.contains(&i);
        view[10 + i * 24] = [if i == 31 { -5. } else { 5. }, if bar { 4. } else { -4. }];
        if i != 31 {
            notes.push(PerformanceNote {
                pitch: if bar { 44 } else { 72 },
                velocity: 65,
                start_seconds: t,
                end_seconds: t + 0.1,
            });
        }
    }
    let complete = PulseTrack {
        beats: beats.clone(),
        downbeats: marks.iter().map(|&i| beats[i]).collect(),
    };
    let mut missed = complete.clone();
    missed.beats.remove(31);
    let tracks = PulseCandidates {
        adaptive: missed,
        meter: complete.clone(),
        guarded: complete,
    };
    let grid = infer_meter_grid(&tracks, &notes, &vec![view; 7]).unwrap();
    assert_eq!(grid.signatures.len(), 2);
    assert_eq!(grid.signatures[0].numerator, 4);
    assert_eq!(grid.signatures[1].tick, 49 * 480);
    assert_eq!(grid.pickup_quarters, 1.);
    for i in marks {
        assert!((grid.grid.position(beats[i]).unwrap() - i as f64).abs() < 1e-6);
    }
}

#[test]
fn a_local_half_speed_run_recovers_between_two_agreeing_phrases() {
    for count in [2, 3, 4] {
        let steps = 40 * count;
        let frames = |i: usize| 10 + i * 21 + i / 5;
        let beats: Vec<_> = (0..=steps).map(|i| frames(i) as f64 / 50.0).collect();
        let mut view = vec![[-5.0; 2]; frames(steps) + 20];
        let mut notes = vec![];
        for (i, &t) in beats.iter().enumerate() {
            view[frames(i)] = [5., if i % count == 0 { 5. } else { -5. }];
            notes.push(PerformanceNote {
                pitch: 62,
                velocity: 75,
                start_seconds: t,
                end_seconds: t + 0.1,
            });
        }
        let full = PulseTrack {
            beats: beats.clone(),
            downbeats: beats.iter().step_by(count).copied().collect(),
        };
        let mut thin = full.clone();
        thin.beats = beats
            .iter()
            .enumerate()
            .filter(|(j, _)| !(12 * count..24 * count).contains(j) || j % 2 == 0)
            .map(|(_, t)| *t)
            .collect();
        thin.downbeats.retain(|d| thin.beats.contains(d));
        let tracks = PulseCandidates {
            adaptive: thin,
            meter: full.clone(),
            guarded: full,
        };
        let grid = infer_meter_grid(&tracks, &notes, &vec![view; 7]).unwrap();
        assert_eq!(grid.signatures.len(), 1);
        assert_eq!(grid.signatures[0].numerator, count as u8);
        for (i, &t) in beats.iter().enumerate() {
            assert!(
                (grid.grid.position(t).unwrap() - i as f64).abs() < 1e-6,
                "count {count}, pulse {i}"
            );
        }
    }
}

#[test]
fn competing_half_and_third_rate_passages_share_a_bar_clock() {
    for count in 2..=4 {
        for step in [15, 22] {
            let len = 72 * count;
            let frame = |i: usize| 15 + i * step + i / 7;
            let beats: Vec<_> = (0..=len).map(|i| frame(i) as f64 / 50.).collect();
            let mut view = vec![[-6.; 2]; frame(len) + 10];
            let notes: Vec<_> = beats
                .iter()
                .enumerate()
                .map(|(i, &t)| {
                    view[frame(i)] = [5., if i % count == 0 { 5. } else { -5. }];
                    PerformanceNote {
                        pitch: 60,
                        velocity: 73,
                        start_seconds: t,
                        end_seconds: t + 0.12,
                    }
                })
                .collect();
            let complete = PulseTrack {
                downbeats: beats.iter().step_by(count).copied().collect(),
                beats: beats.clone(),
            };
            let mut partial = complete.clone();
            partial.beats = beats
                .iter()
                .enumerate()
                .filter_map(|(i, &t)| {
                    let stride = if (12 * count..24 * count).contains(&i) {
                        2
                    } else if (24 * count..36 * count).contains(&i) {
                        3
                    } else {
                        1
                    };
                    (i % stride == 0).then_some(t)
                })
                .collect();
            partial.downbeats.retain(|d| partial.beats.contains(d));
            let tracks = PulseCandidates {
                adaptive: partial,
                meter: complete.clone(),
                guarded: complete,
            };
            let grid = infer_meter_grid(&tracks, &notes, &vec![view; 7]).unwrap();
            assert_eq!(grid.signatures.len(), 1);
            for (i, &time) in beats.iter().enumerate() {
                assert!(
                    (grid.grid.position(time).unwrap() - i as f64).abs() < 1e-6,
                    "beat {i}, count {count}"
                );
            }
        }
    }
}

#[test]
fn model_phase_and_played_subdivisions_support_a_compound_meter_change() {
    for (a, b) in [(2, 3), (3, 2)] {
        let pivot = a * 16;
        let n = pivot + 18 * b;
        let beats: Vec<_> = (0..=n).map(|i| i as f64 * 0.6).collect();
        let mut notes = vec![];
        let mut view = vec![[-5.0; 2]; 30 * (n + 2)];
        for (i, &t) in beats.iter().enumerate() {
            let bar = if i < pivot {
                i % a == 0
            } else {
                (i - pivot) % b == 0
            };
            view[i * 30] = [5., if bar { 5. } else { -5. }];
            for j in 0..3 {
                let start = t + 0.2 * j as f64;
                notes.push(PerformanceNote {
                    pitch: 64 + j,
                    velocity: 70,
                    start_seconds: start,
                    end_seconds: start + 0.1,
                });
            }
        }
        // One decoder keeps imposing the opening grouping throughout.
        let mut labels = PulseTrack {
            downbeats: beats.iter().step_by(a).copied().collect(),
            beats: beats.clone(),
        };
        let adaptive = labels.clone();
        labels.downbeats = beats
            .iter()
            .enumerate()
            .filter(|(i, _)| {
                if *i < pivot {
                    i % a == 0
                } else {
                    (i - pivot) % b == 0
                }
            })
            .map(|(_, t)| *t)
            .collect();
        let tracks = PulseCandidates {
            adaptive,
            meter: labels.clone(),
            guarded: labels,
        };
        let grid = infer_meter_grid(&tracks, &notes, &vec![view; 7]).unwrap();
        assert_eq!(
            grid.signatures
                .iter()
                .map(|s| (s.tick, s.numerator, s.denominator))
                .collect::<Vec<_>>(),
            [
                (0, (a * 3) as u8, 8),
                ((pivot * 720) as u64, (b * 3) as u8, 8)
            ]
        );
    }
}

#[test]
fn subdivision_changes_require_a_shared_written_clock() {
    for (left, right) in [(2, 3), (3, 2)] {
        for keep_tempo in [true, false] {
            let mut frames = vec![10usize];
            for i in 0..64 {
                let div = if i < 32 { left } else { right };
                let gap = if keep_tempo { 12 * div } else { 30 };
                frames.push(frames[i] + gap);
            }
            let beats: Vec<_> = frames.iter().map(|&f| f as f64 / 50.).collect();
            let mut view = vec![[-5.; 2]; frames[64] + 10];
            let mut notes = vec![];
            for (i, &t) in beats.iter().enumerate() {
                let div = if i < 32 { left } else { right };
                view[frames[i]] = [5., if i % 2 == 0 { 5. } else { -5. }];
                if i == 64 {
                    break;
                }
                for j in 0..div {
                    let s = t + (beats[i + 1] - t) * j as f64 / div as f64;
                    notes.push(PerformanceNote {
                        start_seconds: s,
                        end_seconds: s + 0.1,
                        pitch: 60 + j as u8,
                        velocity: 70,
                    });
                }
            }
            let path = PulseTrack {
                beats: beats.clone(),
                downbeats: beats.iter().step_by(2).copied().collect(),
            };
            let tracks = PulseCandidates {
                adaptive: path.clone(),
                guarded: path.clone(),
                meter: path,
            };
            let grid = infer_meter_grid(&tracks, &notes, &vec![view; 7]).unwrap();
            if keep_tempo {
                let expected = |n| if n == 2 { (2, 4) } else { (6, 8) };
                assert_eq!(
                    grid.signatures
                        .iter()
                        .map(|s| (s.numerator, s.denominator))
                        .collect::<Vec<_>>(),
                    [expected(left), expected(right)]
                );
                assert_eq!(grid.signatures[1].tick, 32 * left as u64 * 240);
                assert!((grid.grid.position(beats[64]).unwrap() - 80.).abs() < 1e-6);
            } else {
                assert_eq!(grid.signatures.len(), 1);
            }
        }
    }
}
