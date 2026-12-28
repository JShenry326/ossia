use super::compile_playback;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_ornaments_follow_accidentals_ties_and_arpeggio_direction() {
    let source = r#"\version "2.26.0"
\score {
  \new Staff {
    \key g \major \time 4/4 \tempo 4 = 60
    e'4\prall f'4 e'4\prall g'4 |
    e'4\prall~ e'4\mordent \arpeggioArrowDown <g' b' d''>4\arpeggio c''4 |
    g'16\prallmordent r16 r8 r2. |
  }
  \layout {} \midi {}
}
"#;
    let (_, _, playback, baseline) = compile_playback(source);
    assert_eq!(playback.groups, baseline.groups);
    assert_eq!(playback.systems, baseline.systems);
    assert_eq!(playback.duration_seconds, baseline.duration_seconds);

    let attacks = |start: f64, end: f64| {
        playback.notes.iter().filter(move |note| {
            note.ornament_anchor.is_some() && (start..end).contains(&note.start_seconds)
        })
    };
    let pitches = |start, end| {
        attacks(start, end)
            .map(|note| note.pitch)
            .collect::<Vec<_>>()
    };
    assert_eq!(pitches(0., 1.), [66, 64, 66, 64]);
    assert_eq!(pitches(2., 3.), [65, 64, 65, 64]);
    assert_eq!(pitches(4., 6.), [66, 64, 66, 64]);
    let held = attacks(4., 6.).next_back().unwrap();
    assert_eq!(held.start_seconds + held.duration_seconds, 6.);
    assert_eq!(pitches(6., 7.), [74, 71, 67]);
    assert_eq!(pitches(8., 9.), [69, 67, 69, 67, 66, 67]);
    assert!(attacks(8., 9.).all(|note| (note.duration_seconds - 0.25 / 6.).abs() < 1e-6));
    let untouched = [1., 3., 7.];
    for onset in untouched {
        assert_eq!(
            playback
                .notes
                .iter()
                .find(|note| note.start_seconds == onset),
            baseline
                .notes
                .iter()
                .find(|note| note.start_seconds == onset),
        );
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_trill_spans_follow_the_key_and_stop_before_the_tied_tail() {
    let source = r#"\version "2.26.0"
\score {
  \new Staff {
    \key aes \major \time 3/4 \tempo 4 = 60
    <g bes ees'>4 f4\startTrillSpan <>\stopTrillSpan ees4\startTrillSpan <>\stopTrillSpan |
    d4\startTrillSpan <>\stopTrillSpan c4\startTrillSpan <>\stopTrillSpan bes,4\startTrillSpan <>\stopTrillSpan |
    aes,2~\startTrillSpan <>\stopTrillSpan aes,16 g,32 aes, bes, aes, g, f, |
  }
  \layout {} \midi {}
}
"#;
    let (_, _, playback, baseline) = compile_playback(source);
    assert_eq!(playback.groups, baseline.groups);
    assert_eq!(playback.duration_seconds, baseline.duration_seconds);
    let pitches = playback
        .notes
        .iter()
        .filter(|n| n.ornament_anchor.is_some())
        .map(|n| n.pitch)
        .collect::<Vec<_>>();
    let mut expected = Vec::new();
    for pair in [[55, 53], [53, 51], [51, 50], [50, 48], [48, 46]] {
        expected.extend(pair.repeat(7));
    }
    expected.extend([46, 44].repeat(15));
    assert_eq!(pitches, expected);
    let last = playback
        .notes
        .iter()
        .rfind(|n| n.ornament_anchor.is_some())
        .unwrap();
    assert!((last.start_seconds + last.duration_seconds - 8.25).abs() < 1e-6);
    assert_eq!(
        playback
            .notes
            .iter()
            .filter(|n| n.start_seconds >= 8.25)
            .map(|n| n.pitch)
            .collect::<Vec<_>>(),
        [43, 44, 46, 44, 43, 41]
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_trill_span_respects_explicit_pitch_and_voice() {
    let source = r#"\version "2.26.0"
\score {
  \new Staff <<
    { \tempo 4 = 60 \pitchedTrill c''4\startTrillSpan fis'' d''4\stopTrillSpan e''2 }
    \\ { c'1 }
  >>
  \layout {} \midi {}
}
"#;
    let (_, _, playback, _) = compile_playback(source);
    let pitches = playback
        .notes
        .iter()
        .filter(|n| n.ornament_anchor.is_some())
        .map(|n| n.pitch)
        .collect::<Vec<_>>();
    assert_eq!(pitches, [78, 72].repeat(7));
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_trill_on_skip_requires_a_unique_note_on_the_same_staff() {
    let source = r#"\version "2.26.0"
\score {
  <<
    \new Staff <<
      { \key aes \major \time 3/4 \tempo 4 = 60 <ees' bes' des''>4 s2\trill | s4\trill r4\trill s4\trill }
      \\ { s4 bes'4. b'8 | <c' e'>4 f'4 s4 }
    >>
    \new Staff { c4 d4 e4 | f4 g4 a4 }
  >>
  \layout {} \midi {}
}
"#;
    let (_, _, playback, _) = compile_playback(source);
    let pitches = playback
        .notes
        .iter()
        .filter(|n| n.ornament_anchor.is_some())
        .map(|n| n.pitch)
        .collect::<Vec<_>>();
    assert_eq!(pitches, [72, 70].repeat(11));
    assert!(playback.notes.iter().any(|n| n.pitch == 71
        && (n.start_seconds - 2.5).abs() < 0.001
        && n.ornament_anchor.is_none()));
}
