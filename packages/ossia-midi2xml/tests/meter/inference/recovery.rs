use super::*;

#[test]
fn written_pulse_follows_sustained_subdivisions_and_preserves_bar_times() {
    // A half-pulse pickup, independent of the written beat unit.
    for (count, frames, divisions, den) in [
        (2, 48, 4, 2),
        (3, 52, 4, 2),
        (4, 44, 4, 2),
        (3, 12, 2, 8),
        (3, 14, 2, 8),
        (3, 48, 1, 4),
        (3, 12, 1, 4),
        (2, 25, 4, 4),
    ] {
        let step = frames as f64 / 50.0;
        let first = 0.8;
        let beats: Vec<_> = (0..=count * 24).map(|i| first + i as f64 * step).collect();
        let track = PulseTrack {
            beats: beats.clone(),
            downbeats: beats.iter().step_by(count).copied().collect(),
        };
        let candidates = PulseCandidates {
            adaptive: track.clone(),
            meter: track.clone(),
            guarded: track,
        };
        let mut view = vec![[-6.0; 2]; 50 + frames * beats.len()];
        let note = |t| PerformanceNote {
            pitch: 64,
            velocity: 65,
            start_seconds: t,
            end_seconds: t + 0.08,
        };
        let mut notes = vec![note(first - step / 2.0)];
        for (i, &t) in beats.iter().enumerate() {
            view[40 + i * frames] = [6.0, if i % count == 0 { 6.0 } else { -6.0 }];
            for j in 0..divisions {
                notes.push(note(t + j as f64 * step / divisions as f64));
            }
        }
        let grid = infer_meter_grid(&candidates, &notes, &vec![view; 7]).unwrap();
        let sig = grid.signatures[0];
        assert_eq!(
            (sig.numerator, sig.denominator),
            (count as u8, den),
            "{count} {frames} {divisions}"
        );
        let unit = 4.0 / f64::from(den);
        assert_eq!(grid.pickup_quarters, unit / 2.0);
        assert!(
            (grid.grid.position(beats[count * 4]).unwrap() - (count as f64 * 4.0 + 0.5) * unit)
                .abs()
                < 1e-6
        );
    }
}

#[test]
fn recurrent_model_bars_can_recover_coarser_subdivided_pulses() {
    // One decoder follows every subdivision. Even the intervening
    // onsets have clear beat peaks. Only the bar cycle distinguishes them.
    for (division, count, lead) in [(2, 3, 1), (3, 2, 0), (3, 4, 1)] {
        let n = (count * 24 + lead) * division;
        let frames = |i: usize| 10 + i * 14 + i / 7;
        let fast: Vec<_> = (0..=n).map(|i| frames(i) as f64 / 50.0).collect();
        let slow: Vec<_> = fast.iter().step_by(division).copied().collect();
        let wrong = PulseTrack {
            beats: fast.clone(),
            downbeats: fast.iter().step_by(2).copied().collect(),
        };
        let correct = PulseTrack {
            beats: slow.clone(),
            downbeats: slow.iter().skip(lead).step_by(count).copied().collect(),
        };
        let tracks = PulseCandidates {
            adaptive: wrong.clone(),
            guarded: wrong,
            meter: correct,
        };
        let mut view = vec![[-6.; 2]; frames(n) + 8];
        let mut notes = vec![];
        for (i, &t) in fast.iter().enumerate() {
            let bar = i % (division * count) == lead * division;
            view[frames(i)] = [5., if bar { 4. } else { -5. }];
            notes.push(PerformanceNote {
                pitch: if bar { 42 } else { 65 },
                velocity: 70,
                start_seconds: t,
                end_seconds: t + 0.1,
            });
        }
        let grid = infer_meter_grid(&tracks, &notes, &vec![view; 7]).unwrap();
        let sig = grid.signatures[0];
        let unit = if division == 3 { 1.5 } else { 1.0 };
        assert_eq!(
            (sig.numerator, sig.denominator),
            if division == 3 {
                ((count * 3) as u8, 8)
            } else {
                (count as u8, 4)
            }
        );
        assert_eq!(grid.pickup_quarters, lead as f64 * unit);
        assert!((grid.grid.position(slow[12]).unwrap() - 12. * unit).abs() < 1e-6);
    }
}

#[test]
fn a_consistent_decoder_can_restore_displaced_beats_and_a_pickup() {
    for count in 2..=4 {
        for pickup in 0..count {
            let beats: Vec<_> = (0..=24 * count + pickup)
                .map(|i| (i * 25 + 10 + i / 4) as f64 / 50.0)
                .collect();
            let shifted: Vec<_> = beats
                .iter()
                .enumerate()
                .map(|(i, &t)| if i % 3 == 0 { t } else { t + 0.12 })
                .collect();
            let track = PulseTrack {
                beats: beats.clone(),
                downbeats: beats.iter().skip(pickup).step_by(count).copied().collect(),
            };
            let displaced = PulseTrack {
                downbeats: shifted.iter().step_by(4).copied().collect(),
                beats: shifted,
            };
            let mut view = vec![[-6.0; 2]; beats.len() * 26 + 20];
            let notes: Vec<_> = beats
                .iter()
                .enumerate()
                .map(|(i, &t)| {
                    view[i * 25 + 10 + i / 4] = [5., if i % count == pickup { 5. } else { -6. }];
                    PerformanceNote {
                        pitch: 64,
                        velocity: 72,
                        start_seconds: t,
                        end_seconds: t + 0.22,
                    }
                })
                .collect();
            let paths = PulseCandidates {
                adaptive: displaced,
                guarded: track.clone(),
                meter: track,
            };
            let grid = infer_meter_grid(&paths, &notes, &vec![view; 7]).unwrap();
            assert_eq!(grid.signatures[0].numerator, count as u8);
            assert_eq!(grid.pickup_quarters, pickup as f64);
            assert!((grid.grid.position(beats[11]).unwrap() - 11.).abs() < 1e-6);
        }
    }
}

#[test]
fn a_sparse_accompaniment_cannot_erase_intervening_strong_bars() {
    let beats: Vec<_> = (0..=96).map(|i| i as f64 * 0.34).collect();
    let mut view = vec![[-6.0; 2]; 1700];
    let mut notes = vec![];
    for (i, &t) in beats.iter().enumerate() {
        view[17 * i] = [6., if i % 2 == 0 { 6. } else { -6. }];
        if i % 2 == 0 {
            notes.push(PerformanceNote {
                pitch: 60,
                velocity: 70,
                start_seconds: t,
                end_seconds: t + 0.5,
            });
        }
    }
    let primary = PulseTrack {
        beats: beats.clone(),
        downbeats: beats.iter().step_by(2).copied().collect(),
    };
    let slow = PulseTrack {
        beats: beats.iter().step_by(2).copied().collect(),
        downbeats: beats.iter().step_by(4).copied().collect(),
    };
    let candidates = PulseCandidates {
        adaptive: primary,
        meter: slow.clone(),
        guarded: slow,
    };
    let grid = infer_meter_grid(&candidates, &notes, &vec![view; 7]).unwrap();
    assert!((grid.grid.position(beats[32]).unwrap() - 32.).abs() < 1e-6);
}

#[test]
fn shifted_bar_marks_recover_after_a_filled_rest() {
    // A decoder invents a pulse during a pause. Its following bar labels
    // are noisy, while the other two agree for the next phrase.
    for count in [2, 3] {
        for step in [19, 31] {
            let break_at = 12 * count;
            let times: Vec<_> = (0..=count * 28 + 1)
                .map(|i| (i * step) as f64 / 50.0)
                .collect();
            let marks: Vec<_> = (0..=28).map(|i| i * count + usize::from(i >= 12)).collect();
            let downbeats: Vec<_> = marks.iter().map(|&i| times[i]).collect();
            let clean = PulseTrack {
                beats: times.clone(),
                downbeats: downbeats.clone(),
            };
            let mut noisy = clean.clone();
            noisy.downbeats.remove(11);
            noisy.downbeats.remove(12);
            let candidates = PulseCandidates {
                adaptive: noisy,
                guarded: clean.clone(),
                meter: clean,
            };
            let mut view = vec![[-5.0; 2]; times.len() * step + 5];
            let mut notes = Vec::new();
            for (i, &t) in times.iter().enumerate() {
                view[i * step] = [5., if marks.contains(&i) { 5. } else { -5. }];
                if i != break_at {
                    notes.push(PerformanceNote {
                        pitch: 60,
                        velocity: 72,
                        start_seconds: t,
                        end_seconds: t + 0.1,
                    });
                }
            }
            let grid = infer_meter_grid(&candidates, &notes, &vec![view; 7]).unwrap();
            assert_eq!(grid.signatures.len(), 1);
            for (i, &t) in downbeats.iter().enumerate() {
                assert!(
                    (grid.grid.position(t).unwrap() - (i * count) as f64).abs() < 1e-6,
                    "count {count}, bar {i}"
                );
            }
        }
    }
}
