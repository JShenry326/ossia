use super::{compile_playback, compile_with_midi};
use ossia_score::{build_index, parse_midi, playback_measure_bounds};
use ossia_types::MeasureRange;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_unfolded_midi_repeats_ornaments_and_expressive_measure_bounds() {
    let source = r#"\version "2.26.0"
theme = { \time 4/4 \repeat volta 2 { c'4\trill d'4 e'4 f'4\fermata | } g'1 | }
\score { \new Staff \theme \layout {} }
\score { \unfoldRepeats \new Staff \theme \midi { \tempo 4 = 60 } }
"#;
    let (layout, midi, playback, _) = compile_playback(source);
    assert_eq!(playback.duration_seconds, 14.);
    for (i, span) in playback.systems.iter().take(2).enumerate() {
        let start = 5. * i as f64;
        assert_eq!(span.start_seconds, start);
        let trills = playback.notes.iter().filter(|n| {
            n.ornament_anchor.is_some() && n.start_seconds >= start && n.start_seconds < start + 1.
        });
        assert_eq!(trills.count(), 14);
    }
    assert_eq!(
        playback_measure_bounds(
            &build_index(source),
            &layout,
            &midi,
            MeasureRange { start: 2, end: 2 }
        )
        .unwrap(),
        5. ..10.
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn repeated_pickup_completes_the_short_first_ending() {
    let source = r#"\version "2.26.0"
theme = {
  \time 3/4
  \repeat volta 2 {
    \partial 4 g'4 | c'2. |
    \alternative { { d'2 } { e'2. | } }
  }
  f'2. |
}
\score { \new Staff \theme \layout {} }
\score { \unfoldRepeats \new Staff \theme \midi { \tempo 4 = 60 } }
"#;
    let (_, _, playback, _) = compile_playback(source);
    let visits = playback
        .systems
        .iter()
        .map(|s| (s.measure_start, s.start_seconds))
        .collect::<Vec<_>>();
    assert_eq!(
        visits,
        [
            (1, 0.),
            (2, 1.),
            (3, 4.),
            (1, 6.),
            (2, 7.),
            (4, 10.),
            (5, 13.)
        ]
    );
    let pickups = playback
        .groups
        .iter()
        .filter(|g| g.pitches == [67])
        .collect::<Vec<_>>();
    assert_eq!(pickups.len(), 2);
    assert_eq!(pickups[0].element_ids, pickups[1].element_ids);
    assert_eq!(pickups[1].start_seconds, Some(6.));
    let beats = playback.beats.unwrap();
    assert_eq!([beats[4].index, beats[5].index, beats[6].index], [0, 1, 2]);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn segmented_repeats_follow_shared_bar_numbers_despite_extra_barlines() {
    let staff = |name: &str, durations: [&str; 4]| {
        let [a,b,c,d] = durations.map(|duration| format!(
            r#"<< {{ \context Voice = "ossia-voice-{name}" {{ c'{duration} }} }} \new Voice {{ }} >>"#
        ));
        format!(
            r#"\new Staff {{ \time 4/4 \tempo 4 = 60
          \repeat volta 2 {{ {a} }}
          \repeat volta 2 {{ {b} \bar "|" {c} }}
          {d} \bar "|." }}"#
        )
    };
    let short = staff("short", ["1", "2.", "2.", "1"]);
    let full = staff("full", ["1"; 4]);
    for staves in [format!("{short} {full}"), format!("{full} {short}")] {
        let source = format!(
            r#"\version "2.27.6"
          \score {{ << {staves} >> \layout {{}} \midi {{}} }}"#
        );
        let (layout, bytes, playback) = compile_with_midi(&source);
        assert!(layout.columns.len() > 4);
        let index = build_index(&source);
        let expanded = ossia_score::expand_midi_repeats(&index, &layout, bytes).unwrap();
        let midi = parse_midi(&expanded).unwrap();
        let ossia_score::MidiDivision::Ppqn { ticks_per_quarter } = midi.division else {
            panic!("expected a metered MIDI");
        };
        assert_eq!(midi.end_tick, 28 * u64::from(ticks_per_quarter));
        let mut attacks = midi
            .tracks
            .iter()
            .flat_map(|t| &t.notes)
            .map(|n| n.time)
            .collect::<Vec<_>>();
        attacks.sort_unstable();
        assert_eq!(
            attacks,
            playback
                .notes
                .iter()
                .map(|n| (n.start_seconds * f64::from(ticks_per_quarter)).round() as u64)
                .collect::<Vec<_>>()
        );
        assert_eq!(
            playback
                .systems
                .iter()
                .map(|s| s.measure_start)
                .collect::<Vec<_>>(),
            [1, 1, 2, 3, 2, 3, 4]
        );
        assert_eq!(playback.duration_seconds, 28.);
        assert_eq!(playback.beats.unwrap().len(), 28);
        // The short staff enters its last fragment two beats early.
        // Both staves must jump together at beat 12.
        let crossing = playback
            .notes
            .iter()
            .filter(|n| n.start_seconds == 14. || n.start_seconds == 22.)
            .map(|n| (n.start_seconds, n.duration_seconds))
            .collect::<Vec<_>>();
        assert_eq!(crossing, [(14., 2.), (22., 4.)]);
        assert_eq!(
            playback.systems[4].repeat_passes.as_ref().unwrap()[0].pass,
            2
        );
        assert_eq!(playback.systems[6].start_seconds, 24.);
    }

    let conflicting = full
        .replace("ossia-voice-full", "ossia-voice-other")
        .replacen("volta 2", "volta 3", 1);
    let source = format!(
        r#"\version "2.27.6"
          \score {{ << {full} {conflicting} >> \layout {{}} \midi {{}} }}"#
    );
    let (layout, bytes, playback) = compile_with_midi(&source);
    let index = build_index(&source);
    assert_eq!(
        ossia_score::expand_midi_repeats(&index, &layout, bytes.clone()).unwrap(),
        bytes
    );
    assert_eq!(playback.duration_seconds, 16.);
    assert!(playback.systems.iter().all(|s| s.repeat_passes.is_none()));
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn pickup_clock_ignores_grace_time_and_follows_named_music() {
    for body in [r"\grace { d'16 } \partial 4", r"\partial 4 \grace { d'16 }"] {
        let source = format!(
            r#"\version "2.27.6"
        \score {{ \new Staff {{ \time 4/4 \tempo 4 = 60 {body} c'4 | d'1 | e'1 }} \layout {{}} \midi {{}} }}"#
        );
        let (_, _, playback) = compile_with_midi(&source);
        assert_eq!(playback.beats.unwrap()[0].index, 3);
        assert!((playback.systems[1].start_seconds - 1.).abs() < 0.1);
    }
    for (defs, intro) in [(r"intro = { c'1 }", r"\intro"), ("", "c'1")] {
        let source = format!(
            r#"\version "2.27.6"
        {defs}
        \score {{ \new Staff {{ \time 4/4 \tempo 4 = 60 {intro} \partial 2 d'2 }} \layout {{}} \midi {{}} }}"#
        );
        let (_, _, playback) = compile_with_midi(&source);
        assert_eq!(playback.beats.unwrap()[0].index, 0);
        assert_eq!(playback.systems[1].start_seconds, 4.);
        assert_eq!(playback.duration_seconds, 6., "{intro}");
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn mixed_repeat_requires_a_witness_at_the_declared_jump() {
    let fragments = |duration: &str| {
        format!(
            r#"\new Staff {{ \time 4/4 \tempo 4 = 60
        \repeat volta 2 {{ << {{ \context Voice = "ossia-voice-a" {{ c'{duration} }} }} \new Voice {{}} >> }}
        << {{ \context Voice = "ossia-voice-a" {{ d'1 }} }} \new Voice {{}} >> \bar "|"
        << {{ \context Voice = "ossia-voice-a" {{ e'1 }} }} \new Voice {{}} >> \bar "|." }}"#
        )
    };
    for (duration, other, order) in [
        (
            "1",
            r"\new Staff { \repeat volta 2 { g1 } a1 | b1 }",
            vec![1, 1, 2, 3],
        ),
        ("2", r"\new Staff { g1 | a1 | b1 }", vec![1, 2, 3]),
        (
            "2",
            r"\new Staff { \repeat volta 2 { g1 } a1 | b1 }",
            vec![1, 1, 2, 3],
        ),
    ] {
        let source = format!(
            r#"\version "2.27.6"
          \score {{ << {} {other} >> \layout {{}} \midi {{}} }}"#,
            fragments(duration)
        );
        let (layout, bytes, playback) = compile_with_midi(&source);
        let expanded =
            ossia_score::expand_midi_repeats(&build_index(&source), &layout, bytes.clone())
                .unwrap();
        assert_eq!(
            playback
                .systems
                .iter()
                .map(|s| s.measure_start)
                .collect::<Vec<_>>(),
            order,
            "{source}"
        );
        assert_eq!(playback.duration_seconds, order.len() as f64 * 4.);
        assert_eq!(expanded == bytes, order.len() == 3);
    }
}

fn repeated_fragments(first: &str, last: &str) -> String {
    let fragment = |music: &str| {
        format!(r#"<< {{ \context Voice = "ossia-voice-test" {{ {music} }} }} \new Voice {{}} >>"#)
    };
    format!(
        r#"\new Staff {{ \time 4/4 \tempo 4 = 60
        \repeat volta 2 {{ {} }} {} \bar "|" {} \bar "|." }}"#,
        fragment(first),
        fragment("e'1"),
        fragment(last)
    )
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn final_rest_survives_folded_and_unfolded_repeats() {
    let staff = repeated_fragments("c'1", "r1");
    for unfold in ["", r"\unfoldRepeats"] {
        let source = format!(
            r#"\version "2.27.6"
          theme = {staff}
          \score {{ \theme \layout {{}} }}
          \score {{ {unfold} \theme \midi {{}} }}"#
        );
        let (layout, bytes, p) = compile_with_midi(&source);
        let index = build_index(&source);
        let expanded = ossia_score::expand_midi_repeats(&index, &layout, bytes.clone()).unwrap();
        assert_eq!(
            p.systems
                .iter()
                .map(|s| s.measure_start)
                .collect::<Vec<_>>(),
            [1, 1, 2, 3]
        );
        assert_eq!(
            p.notes.iter().map(|n| n.pitch).collect::<Vec<_>>(),
            [60, 60, 64]
        );
        assert_eq!(p.duration_seconds, 16.);
        if !unfold.is_empty() {
            assert_eq!(expanded, bytes);
        }
        assert_eq!(
            ossia_score::expand_midi_repeats(&index, &layout, expanded.clone()).unwrap(),
            expanded
        );
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn initial_grace_does_not_add_an_extra_beat_offset_on_repeats() {
    let staff = repeated_fragments(r"\grace { d'16 } c'1", "f'1");
    let source = format!(r#"\version "2.27.6" \score {{ {staff} \layout {{}} \midi {{}} }}"#);
    let (layout, bytes, p) = compile_with_midi(&source);
    let original = parse_midi(&bytes).unwrap();
    let expanded = ossia_score::expand_midi_repeats(&build_index(&source), &layout, bytes).unwrap();
    let midi = parse_midi(&expanded).unwrap();
    let ossia_score::MidiDivision::Ppqn { ticks_per_quarter } = midi.division else {
        panic!()
    };
    assert_eq!(
        midi.end_tick,
        original.end_tick + 4 * u64::from(ticks_per_quarter)
    );
    assert_eq!(
        p.notes.iter().map(|n| n.pitch).collect::<Vec<_>>(),
        [62, 60, 62, 60, 64, 65]
    );
    assert!((p.notes[3].start_seconds - p.notes[1].start_seconds - 4.).abs() < 0.001);
    assert!(
        (p.duration_seconds - midi.end_tick as f64 / f64::from(ticks_per_quarter)).abs() < 0.001
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn unrelated_repeats_do_not_disable_staff_voltas() {
    let staff = repeated_fragments("c'1", "f'1");
    for (defs, other) in [
        (r"unused = { \repeat volta 2 { d1 } }", ""),
        (
            "",
            r"\new Staff { \repeat volta 2 { g1 } \repeat tremolo 4 { a8 b8 } c1 }",
        ),
    ] {
        let source = format!(
            r#"\version "2.27.6"
            {defs}
            \score {{ << {staff} {other} >> \layout {{}} \midi {{}} }}"#
        );
        let (_, _, p) = compile_with_midi(&source);
        assert_eq!(
            p.systems
                .iter()
                .map(|s| s.measure_start)
                .collect::<Vec<_>>(),
            [1, 1, 2, 3],
            "{source}"
        );
    }
}
