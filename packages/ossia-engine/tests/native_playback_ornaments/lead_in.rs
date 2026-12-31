use super::compile_playback;
use ossia_score::{build_index, playback_measure_bounds};
use ossia_types::MeasureRange;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_silent_lead_in_preserves_pickup_and_measure_times() {
    let source = r#"\version "2.26.0"
\score {
  <<
    \new Devnull { \grace { s4*1250/225 } s1 }
    \new Staff { \partial 32*8 \time 3/4 \tempo 4 = 120 c'4 | d'4 e'4 f'4 | }
  >>
  \layout {} \midi {}
}
"#;
    let (layout, midi, playback, _) = compile_playback(source);
    assert_eq!(playback.notes.len(), 4);
    for (i, note) in playback.notes.iter().enumerate() {
        let time = 1.25 + i as f64 * 0.5;
        assert!((note.start_seconds - time).abs() < 0.001);
        assert!(
            playback
                .groups
                .iter()
                .any(|g| g.pitches.contains(&note.pitch)
                    && g.start_seconds.is_some_and(|t| (t - time).abs() < 0.001))
        );
    }
    let second = playback_measure_bounds(
        &build_index(source),
        &layout,
        &midi,
        MeasureRange { start: 2, end: 2 },
    )
    .unwrap();
    assert_eq!(second, 1.75..3.25);
}

#[test]
#[ignore = "requires native LilyPond"]
fn native_lead_in_is_independent_of_initial_and_later_tempos() {
    let source = r#"\version "2.26.0"
\score {
  <<
    \new Devnull { \grace { s4*750/225 } s1 }
    \new Staff { \tempo 4 = 150 c'4 d'4 \tempo 4 = 60 e'4 f'4 }
  >>
  \layout {} \midi {}
}
"#;
    let (_, midi, playback, _) = compile_playback(source);
    assert_eq!(playback.notes.len(), 4);
    for (note, expected) in playback.notes.iter().zip([0.75, 1.15, 1.55, 2.55]) {
        assert!((note.start_seconds - expected).abs() < 0.001, "{note:?}");
    }
    assert_eq!(
        midi.tempos
            .iter()
            .map(|change| change.microseconds_per_quarter)
            .collect::<Vec<_>>(),
        [1_000_000, 400_000, 1_000_000]
    );
}
