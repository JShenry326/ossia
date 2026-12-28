use super::*;

#[test]
fn staff_alignment_uses_clef_when_a_system_has_missing_staves() {
    use ossia_models::copisteria::{plan_parts, BoxStaff, BoxSystem, Head, Reading};
    use std::collections::BTreeMap;
    let staves: Vec<_> = (0..4)
        .map(|i| BoxStaff {
            bars: vec![i],
            spacing: 10.0,
            top: (i * 50) as f64,
            bottom: (i * 50 + 40) as f64,
            left: 0.0,
            right: 100.0,
            line_left: None,
            system: None,
            position: None,
        })
        .collect();
    let systems = vec![
        BoxSystem {
            staves: vec![0, 1, 2],
            columns: vec![],
        },
        BoxSystem {
            staves: vec![3],
            columns: vec![],
        },
    ];
    let readings: BTreeMap<_, _> = ["G2", "C3", "F4", "F4"]
        .iter()
        .enumerate()
        .map(|(i, clef)| {
            let mut heads = BTreeMap::new();
            heads.insert(
                "clef".into(),
                Head {
                    value: serde_json::json!(clef),
                    probability: 1.0,
                },
            );
            (
                i,
                Reading {
                    real: 1.0,
                    heads,
                    time_probabilities: vec![],
                    chord: None,
                    tie: None,
                    onset: None,
                    onset_probability: None,
                    onset_beats: vec![],
                    onset_fractions: vec![],
                    tuplets: vec![],
                },
            )
        })
        .collect();
    let result = plan_parts(&[], &staves, &systems, &readings).unwrap();
    assert_eq!(
        result
            .plans
            .iter()
            .map(|p| p.staves.clone())
            .collect::<Vec<_>>(),
        vec![vec![0], vec![1], vec![2]]
    );
    assert_eq!(result.placements[1], BTreeMap::from([(2, 3)]));
}

#[test]
fn measure_state_preserves_unknown_values_and_rejects_partial_updates() {
    use ossia_models::copisteria::{Head, MeasureState, Reading};
    use std::collections::BTreeMap;
    let mut heads = BTreeMap::new();
    for (name, value) in [
        ("key", serde_json::json!(2)),
        ("time", serde_json::Value::Null),
        ("clef", serde_json::json!("F4")),
    ] {
        heads.insert(
            name.to_string(),
            Head {
                value,
                probability: 1.0,
            },
        );
    }
    let mut reading = Reading {
        real: 1.0,
        heads,
        time_probabilities: vec![],
        chord: None,
        tie: None,
        onset: None,
        onset_probability: None,
        onset_beats: vec![],
        onset_fractions: vec![],
        tuplets: vec![],
    };
    let mut state = MeasureState::default();
    state.advance(Some(&reading)).unwrap();
    assert_eq!(
        state,
        MeasureState {
            key: 2,
            time: "4/4".into(),
            clef: "F4".into()
        }
    );
    reading.heads.remove("clef");
    reading.heads.get_mut("key").unwrap().value = serde_json::json!(-3);
    assert!(state.advance(Some(&reading)).is_err());
    assert_eq!(state.key, 2);
}

#[test]
fn voice_assembly_tracks_chords_gaps_grace_and_tuplets() {
    use ossia_models::copisteria::{assemble_voices, NotatedEvent};
    use std::collections::BTreeMap;
    let note = |symbol, x, chord, grace: &str, tuplet: &str, onset| NotatedEvent {
        symbol,
        x,
        kind: EventKind::Note,
        note_type: "eighth".into(),
        dots: 0,
        voice: 1,
        chord,
        grace: grace.into(),
        tuplet: tuplet.into(),
        step: Some('C'),
        octave: Some(4),
        alter: 0,
        accidental: None,
        tie: false,
        unpitched: false,
        stem: None,
        marks: Vec::new(),
        onset,
        onset_probability: if onset.is_some() { 1.0 } else { 0.0 },
        rhythm_evidence: None,
        copied: false,
    };
    let mut events = vec![
        note(0, 0.0, false, "acc", "none", None),
        note(1, 10.0, false, "none", "3/2", Some(1.0)),
        note(2, 10.1, true, "none", "none", None),
        note(3, 20.0, false, "none", "3/2", None),
        note(4, 30.0, false, "none", "3/2", None),
    ];
    let mut readings = BTreeMap::new();
    // Empty onset distributions model a reading without rhythm evidence.
    for i in 1..5 {
        readings.insert(
            i,
            ossia_models::copisteria::Reading {
                real: 1.0,
                heads: BTreeMap::new(),
                time_probabilities: vec![],
                chord: None,
                tie: None,
                onset: None,
                onset_probability: None,
                onset_beats: vec![],
                onset_fractions: vec![],
                tuplets: vec![],
            },
        );
    }
    let result = assemble_voices(&mut events, &readings, 5.0, true, None).unwrap();
    let voice = &result.items[&1];
    assert_eq!(
        voice.iter().map(|e| e.event).collect::<Vec<_>>(),
        [Some(0), None, Some(1), Some(2), Some(3), Some(4)]
    );
    assert_eq!(voice[0].duration, num_rational::Ratio::from_integer(0));
    assert_eq!(voice[1].duration, num_rational::Ratio::from_integer(1));
    for item in &voice[2..] {
        assert_eq!(item.duration, num_rational::Ratio::new(1, 3));
    }
    assert_eq!(voice[2].tuplet_mark, Some("start"));
    assert_eq!(voice[5].tuplet_mark, Some("stop"));
    assert_eq!(events[2].tuplet, "3/2");
}

#[test]
fn missed_bar_revision_requires_overfull_voice_and_ink_stroke() {
    use ossia_models::copisteria::{
        missed_bar_lines, BoxStaff, BoxSystem, Head, InkMask, Reading, Symbol,
    };
    use std::collections::BTreeMap;
    let symbol = |bounds: [f64; 4]| Symbol {
        class_id: 0,
        posterior: vec![],
        probability: 1.0,
        count: 1,
        bounds,
        attributes: BTreeMap::new(),
        attribute_probability: BTreeMap::new(),
        attribute_distribution: BTreeMap::new(),
        staff: Some(0),
        bar: Some(0),
        synthetic: false,
    };
    let mut symbols = vec![symbol([0.0, 10.0, 100.0, 30.0])];
    for x in [10.0, 20.0, 70.0, 80.0] {
        symbols.push(symbol([x, 18.0, x + 2.0, 22.0]));
    }
    let reading = |values: Vec<(&str, serde_json::Value)>| Reading {
        real: 1.0,
        heads: values
            .into_iter()
            .map(|(key, value)| {
                (
                    key.to_owned(),
                    Head {
                        value,
                        probability: 1.0,
                    },
                )
            })
            .collect(),
        time_probabilities: vec![],
        chord: None,
        tie: None,
        onset: None,
        onset_probability: None,
        onset_beats: vec![],
        onset_fractions: vec![],
        tuplets: vec![],
    };
    let mut readings = BTreeMap::from([(
        0,
        reading(vec![
            ("time", serde_json::json!("2/4")),
            ("cls", serde_json::json!("measure")),
        ]),
    )]);
    for i in 1..5 {
        readings.insert(
            i,
            reading(vec![
                ("cls", serde_json::json!("note_quarter")),
                ("dots", serde_json::json!(0)),
                ("voice", serde_json::json!(1)),
                ("grace", serde_json::json!("none")),
                ("tup", serde_json::json!("none")),
            ]),
        );
    }
    let staff = BoxStaff {
        bars: vec![0],
        spacing: 5.0,
        top: 10.0,
        bottom: 30.0,
        left: 0.0,
        right: 100.0,
        line_left: None,
        system: Some(0),
        position: Some(0),
    };
    let systems = [BoxSystem {
        staves: vec![0],
        columns: vec![vec![0]],
    }];
    let mut mask = InkMask {
        data: vec![0; 100 * 40],
        width: 100,
        height: 40,
    };
    for y in 11..29 {
        mask.data[y * 100 + 50] = 1;
    }
    assert_eq!(
        missed_bar_lines(
            &symbols,
            std::slice::from_ref(&staff),
            &systems,
            &readings,
            &mask
        )
        .unwrap(),
        BTreeMap::from([(0, vec![50.0])])
    );
    mask.data.fill(0);
    assert!(
        missed_bar_lines(&symbols, &[staff], &systems, &readings, &mask)
            .unwrap()
            .is_empty()
    );
}
