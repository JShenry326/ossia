use super::compile_with_midi;
use ossia_score::{build_index, parse_midi};
use ossia_types::ScorePlayback;

fn check_folded_performance(source: &str, seconds: f64, ticks: u64) -> ScorePlayback {
    let (layout, bytes, playback) = compile_with_midi(source);
    let index = build_index(source);
    let expanded = ossia_score::expand_midi_repeats(&index, &layout, bytes).unwrap();
    let midi = parse_midi(&expanded).unwrap();
    assert!((playback.duration_seconds - seconds).abs() < 0.001);
    assert_eq!(midi.end_tick, ticks);
    assert_eq!(
        ossia_score::expand_midi_repeats(&index, &layout, expanded.clone()).unwrap(),
        expanded
    );
    playback
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn folded_adjacent_repeats_share_a_measure() {
    let source = r#"\version "2.26.0"
theme = { \time 3/4 \partial 4
  \repeat volta 2 { c'4 | d'2 }
  \repeat volta 3 { e'4 | f'2 }
}
\score { \new Staff \theme \layout {} \midi { \tempo 4 = 60 } }
"#;
    let p = check_folded_performance(source, 15., 15 * 384);
    assert_eq!(
        p.notes.iter().map(|n| n.pitch).collect::<Vec<_>>(),
        [60, 62, 60, 62, 64, 65, 64, 65, 64, 65]
    );
    assert_eq!(
        p.systems
            .iter()
            .map(|s| (s.measure_start, s.start_seconds as u32))
            .collect::<Vec<_>>(),
        [
            (1, 0),
            (2, 1),
            (1, 3),
            (2, 4),
            (3, 6),
            (4, 7),
            (3, 9),
            (4, 10),
            (3, 12),
            (4, 13)
        ]
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn folded_compressed_control_voice_matches_explicit_bars() {
    let source = r#"\version "2.26.0"
control = { \time 3/4 \repeat volta 2 { s2.*3 } \alternative { { s2. } { s2. } } }
theme = { c'2. | d'2. | e'2. | f'2. | g'2. | }
\score { \new Staff << \theme \control >> \layout {} \midi { \tempo 4 = 60 } }
"#;
    let p = check_folded_performance(source, 24., 24 * 384);
    let explicit =
        check_folded_performance(&source.replace("s2.*3", "s2. | s2. | s2."), 24., 24 * 384);
    let pitches = |p: &ScorePlayback| p.notes.iter().map(|n| n.pitch).collect::<Vec<_>>();
    assert_eq!(pitches(&p), [60, 62, 64, 65, 60, 62, 64, 67]);
    assert_eq!(pitches(&p), pitches(&explicit));
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn folded_study_repeats_both_pickups_in_their_printed_columns() {
    let p = check_folded_performance(
        include_str!("../../../../tests/fixtures/playback/sor-original.ly"),
        144.,
        73728,
    );
    let order = (1..=9).chain(1..=9).chain(10..=26).chain(10..=26);
    assert!(p.systems.iter().map(|s| s.measure_start).eq(order));
    assert_eq!(p.notes.len(), 404);
    for (i, time) in [(0, 0.), (9, 24.), (18, 48.), (35, 96.)] {
        let span = &p.systems[i];
        assert_eq!(span.start_seconds, time);
        assert_eq!(
            span.repeat_passes.as_ref().unwrap()[0].start_measure,
            span.measure_start
        );
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn folded_partita_visits_each_ending_once() {
    let p = check_folded_performance(
        include_str!("../../../../tests/fixtures/playback/violin-partita.ly"),
        360.46875,
        73824,
    );
    let order = (1..=13)
        .chain(1..=12)
        .chain(14..=26)
        .chain(15..=25)
        .chain([27]);
    assert!(p.systems.iter().map(|s| s.measure_start).eq(order));
}
