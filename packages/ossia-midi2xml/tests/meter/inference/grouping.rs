use super::*;

#[test]
fn alternating_downbeats_distinguish_four_from_two_without_changing_the_pulse() {
    for (frames, pickup) in [(16, 0), (25, 1), (48, 0)] {
        let beats: Vec<_> = (0..=64 + pickup)
            .map(|i| (i * frames + i / 5) as f64 / 50.0)
            .collect();
        let track = PulseTrack {
            beats: beats.clone(),
            downbeats: beats.iter().skip(pickup).step_by(2).copied().collect(),
        };
        let candidates = PulseCandidates {
            adaptive: track.clone(),
            meter: track.clone(),
            guarded: track,
        };
        for (chords, contrast, expected) in [
            (true, true, 4),
            (true, false, 2),
            (false, true, 2),
            (false, false, 2),
        ] {
            let mut view = vec![[-6.0; 2]; 68 * frames];
            let mut notes = Vec::new();
            for (i, &t) in beats.iter().enumerate() {
                let frame = i * frames + i / 5;
                let phase = (i + 4 - pickup) % 4;
                view[frame][0] = 5.0;
                if phase % 2 == 0 {
                    view[frame][1] = if contrast && phase == 2 { 1.0 } else { 2.0 };
                }
                let size = if chords && phase == 0 { 3 } else { 1 };
                for j in 0..size {
                    notes.push(PerformanceNote {
                        pitch: 60 + 4 * j,
                        velocity: 70,
                        start_seconds: t + 0.005 * f64::from(j),
                        end_seconds: t + 0.25,
                    });
                }
            }
            let result = infer_meter_grid(&candidates, &notes, &vec![view; 7]).unwrap();
            assert_eq!(result.signatures.len(), 1);
            assert_eq!(result.signatures[0].numerator, expected);
            assert_eq!(result.signatures[0].denominator, 4);
            assert_eq!(result.pickup_quarters, pickup as f64);
            for (i, &t) in beats.iter().enumerate() {
                assert!((result.grid.position(t).unwrap() - i as f64).abs() < 1e-6);
            }
        }
    }
}

#[test]
fn recurring_chord_accents_recover_a_pulse_that_drifted_into_subdivisions() {
    for (count, division, pickup) in [(3, 2, 1), (4, 2, 0), (2, 3, 1), (3, 3, 0)] {
        let steps = count * 10 + pickup;
        let mut notes = vec![];
        let mut times = vec![0.1];
        for i in 0..steps {
            let start = times[i];
            let duration = 0.58 + i as f64 * 0.003;
            times.push(start + duration);
            for k in 0..division {
                let size = if k != 0 {
                    1
                } else if i % count == pickup {
                    4
                } else {
                    2
                };
                let t = start + duration * k as f64 / division as f64;
                for j in 0..size {
                    notes.push(PerformanceNote {
                        pitch: 55 + 5 * j,
                        velocity: 70,
                        start_seconds: t + 0.003 * f64::from(j),
                        end_seconds: t + 0.1,
                    });
                }
            }
        }
        let mut view = vec![[-5.0; 2]; (times[steps] * 50.0) as usize + 20];
        for &t in &times {
            view[(t * 50.0).round() as usize][0] = 5.0;
        }
        let mut drift = times[..steps / 2].to_vec();
        for pair in times[steps / 2..].windows(2) {
            drift.extend([pair[0], (pair[0] + pair[1]) / 2.0]);
        }
        let track = PulseTrack {
            downbeats: drift.iter().step_by(2).copied().collect(),
            beats: drift,
        };
        let candidates = PulseCandidates {
            adaptive: track.clone(),
            meter: track,
            guarded: PulseTrack {
                beats: times.clone(),
                downbeats: vec![],
            },
        };
        let grid = infer_meter_grid(&candidates, &notes, &vec![view; 7]).unwrap();
        let unit = division as f64 / 2.0;
        assert_eq!(grid.signatures.len(), 1);
        let sig = grid.signatures[0];
        assert_eq!(
            (sig.numerator, sig.denominator),
            if division == 2 {
                (count as u8, 4)
            } else {
                (3 * count as u8, 8)
            }
        );
        assert_eq!(grid.pickup_quarters, pickup as f64 * unit);
        assert!((grid.grid.position(times[steps]).unwrap() - steps as f64 * unit).abs() < 1e-6);
    }
}

#[test]
fn an_isolated_early_downbeat_cannot_erase_a_pickup() {
    for count in 2..=4 {
        let beats: Vec<_> = (0..=16 * count + 1).map(|i| i as f64 * 0.5).collect();
        let mut downbeats = vec![0.0];
        downbeats.extend(beats.iter().skip(1).step_by(count).copied());
        let mut view = vec![[-6.0; 2]; 25 * beats.len()];
        let mut notes = vec![];
        for (i, &t) in beats.iter().enumerate() {
            view[25 * i][0] = 6.0;
            if i % count == 1 {
                view[25 * i][1] = 6.0;
            }
            notes.push(PerformanceNote {
                pitch: 60,
                velocity: 80,
                start_seconds: t,
                end_seconds: t + 0.2,
            });
        }
        let track = PulseTrack { beats, downbeats };
        let candidates = PulseCandidates {
            adaptive: track.clone(),
            meter: track.clone(),
            guarded: track,
        };
        let meter = infer_meter_grid(&candidates, &notes, &vec![view; 7]).unwrap();
        assert_eq!(meter.pickup_quarters, 1.0);
        assert_eq!(meter.signatures[0].numerator, count as u8);
    }
}

#[test]
fn recurring_bass_and_velocity_disambiguate_bar_and_pulse_level_together() {
    // All subdivisions look like equally good beats to the model. A bass entry
    // marks each bar, and played accents separate beats from subdivisions.
    for (division, count, pickup) in [(2, 3, 1), (2, 4, 2), (3, 2, 1), (3, 3, 0), (1, 4, 1)] {
        for step in [12, 18] {
            let n = division * (count * 12 + pickup);
            let frame = |i: usize| 30 + step * i + i / 5;
            let beats: Vec<_> = (0..=n).map(|i| frame(i) as f64 / 50.0).collect();
            let mut view = vec![[-5.0; 2]; frame(n + 1)];
            let mut notes = Vec::new();
            for (i, &t) in beats.iter().enumerate() {
                let main = i % division == 0;
                let bar = i % (division * count) == pickup * division;
                view[frame(i)] = [5.0, if bar && i % 5 != 0 { 2.0 } else { -2.0 }];
                notes.push(PerformanceNote {
                    pitch: if bar { 40 } else { 65 },
                    velocity: if main { 86 } else { 48 },
                    start_seconds: t,
                    end_seconds: t + 0.12,
                });
            }
            let track = PulseTrack {
                downbeats: beats.iter().step_by(2).copied().collect(),
                beats: beats.clone(),
            };
            let candidates = PulseCandidates {
                adaptive: track.clone(),
                meter: track.clone(),
                guarded: track,
            };
            let grid = infer_meter_grid(&candidates, &notes, &vec![view; 7]).unwrap();
            let unit = if division == 3 { 1.5 } else { 1.0 };
            let expected = if division == 3 {
                (count as u8 * 3, 8)
            } else {
                (count as u8, 4)
            };
            let sig = grid.signatures[0];
            assert_eq!(
                (sig.numerator, sig.denominator),
                expected,
                "{division} {count} {pickup}"
            );
            assert_eq!(grid.pickup_quarters, pickup as f64 * unit);
            assert!(
                (grid.grid.position(beats[division * count]).unwrap() - count as f64 * unit).abs()
                    < 1e-6
            );
        }
    }
}

#[test]
fn opening_marks_from_agreeing_tracks_outweigh_a_late_phase_bias() {
    for count in 2..=4 {
        let n = count * 24;
        let beats: Vec<_> = (0..=n).map(|i| i as f64 * 0.48).collect();
        let mut view = vec![[-5.0; 2]; 24 * (n + 1)];
        let mut notes = Vec::new();
        for (i, &t) in beats.iter().enumerate() {
            view[i * 24] = [
                5.0,
                if i % count == usize::from(i >= count * 8) {
                    4.0
                } else {
                    -4.0
                },
            ];
            notes.push(PerformanceNote {
                pitch: 60,
                velocity: 72,
                start_seconds: t,
                end_seconds: t + 0.2,
            });
        }
        let track = PulseTrack {
            downbeats: beats.iter().step_by(count).copied().collect(),
            beats: beats.clone(),
        };
        let mut noisy = track.clone();
        noisy.downbeats = beats
            .iter()
            .enumerate()
            .filter(|(i, _)| *i % count == usize::from(*i >= count * 8))
            .map(|(_, t)| *t)
            .collect();
        let candidates = PulseCandidates {
            adaptive: noisy,
            meter: track.clone(),
            guarded: track,
        };
        let grid = infer_meter_grid(&candidates, &notes, &vec![view; 7]).unwrap();
        assert_eq!(grid.pickup_quarters, 0.0);
        assert_eq!(grid.signatures[0].numerator, count as u8);
    }
}

#[test]
fn speed_alone_cannot_merge_fast_two_beat_bars() {
    for (frames, contrast, expected) in
        [(9, false, 2), (11, false, 2), (10, true, 2), (24, false, 2)]
    {
        let beats: Vec<_> = (0..=96).map(|i| (i * frames) as f64 / 50.0).collect();
        let mut view = vec![[-6.0; 2]; 97 * frames];
        let mut notes = vec![];
        for (i, &t) in beats.iter().enumerate() {
            view[i * frames] = [5.0, if contrast && i % 2 == 1 { -5.0 } else { 4.0 }];
            notes.push(PerformanceNote {
                pitch: 64,
                velocity: 70,
                start_seconds: t,
                end_seconds: t + 0.09,
            });
        }
        let track = PulseTrack {
            downbeats: beats.iter().step_by(2).copied().collect(),
            beats: beats.clone(),
        };
        let candidates = PulseCandidates {
            adaptive: track.clone(),
            guarded: track.clone(),
            meter: track,
        };
        let grid = infer_meter_grid(&candidates, &notes, &vec![view; 7]).unwrap();
        assert_eq!(grid.signatures[0].numerator, expected);
        assert!((grid.grid.position(beats[60]).unwrap() - 60.0).abs() < 1e-6);
    }
}

#[test]
fn competing_grids_require_both_pulse_and_bar_evidence() {
    let beats: Vec<_> = (0..=64).map(|i| i as f64 * 0.6).collect();
    let mut view = vec![[-5.0; 2]; 65 * 30];
    let notes: Vec<_> = beats
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            view[i * 30] = [5.0, if i % 4 == 0 { 5.0 } else { -5.0 }];
            PerformanceNote {
                pitch: 64,
                velocity: 70,
                start_seconds: t,
                end_seconds: t + 0.22,
            }
        })
        .collect();
    let track = |offset: f64, phase: usize, count: usize| {
        let pulses: Vec<_> = beats
            .iter()
            .enumerate()
            .map(|(i, t)| t + if i % 2 == 1 { offset } else { 0.0 })
            .collect();
        PulseTrack {
            downbeats: pulses.iter().skip(phase).step_by(count).copied().collect(),
            beats: pulses,
        }
    };
    for (guarded, corrected) in [(track(0.0, 0, 4), true), (track(0.10, 0, 4), false)] {
        let candidates = PulseCandidates {
            adaptive: track(0.09, 0, 4),
            meter: track(0.0, 0, 4),
            guarded,
        };
        let grid = infer_meter_grid(&candidates, &notes, &vec![view.clone(); 7]).unwrap();
        let err = (grid.grid.position(beats[1]).unwrap() - 1.0).abs();
        assert_eq!(err < 1e-6, corrected, "{err} {:?}", grid.signatures);
        if corrected {
            assert_eq!(grid.signatures[0].numerator, 4);
        }
    }
    // The note timings are already exact. Re-labelling the same onsets as
    // more frequent bars adds no timing evidence for a meter change.
    let candidates = PulseCandidates {
        adaptive: track(0.0, 0, 4),
        meter: track(0.0, 0, 2),
        guarded: track(0.0, 0, 2),
    };
    let views = vec![view; 7];
    let grid = infer_meter_grid(&candidates, &notes, &views).unwrap();
    assert_eq!(grid.signatures[0].numerator, 4);

    // Two decoders agree on pulses in the lead-in, but both stop before
    // the first attack. Their incomplete paths must not veto a valid grid.
    let early = PulseTrack {
        beats: (0..=64).map(|i| i as f64 * 0.2).collect(),
        downbeats: vec![],
    };
    let candidates = PulseCandidates {
        adaptive: track(0.0, 0, 4),
        meter: early.clone(),
        guarded: early,
    };
    let grid = infer_meter_grid(&candidates, &notes[24..], &views).unwrap();
    assert_eq!(grid.signatures[0].numerator, 4);
}
