use super::compile_with_midi;
use ossia_score::{build_index, parse_midi};

fn check_mixed_spacers(music: &str, beats: u64, expected: &[(u64, u8)]) {
    let source = format!(
        r#"\version "2.26.0"
theme = {{ \time 4/4 {music} }}
\score {{ \new Staff \theme \layout {{}} \midi {{ \tempo 4 = 60 }} }}
"#
    );
    let (layout, bytes, playback) = compile_with_midi(&source);
    let index = build_index(&source);
    let expanded = ossia_score::expand_midi_repeats(&index, &layout, bytes).unwrap();
    let midi = parse_midi(&expanded).unwrap();
    let attacks = midi
        .tracks
        .iter()
        .flat_map(|t| &t.notes)
        .map(|n| (n.time, n.note))
        .collect::<Vec<_>>();
    assert_eq!(
        attacks,
        expected
            .iter()
            .map(|(beat, pitch)| (beat * 384, *pitch))
            .collect::<Vec<_>>(),
        "{music}"
    );
    assert_eq!(midi.end_tick, beats * 384);
    assert_eq!(playback.duration_seconds, beats as f64);
    assert!(
        playback
            .notes
            .iter()
            .map(|n| (n.start_seconds, n.pitch))
            .eq(expected.iter().map(|&(b, p)| (b as f64, p)))
    );
    assert_eq!(
        ossia_score::expand_midi_repeats(&index, &layout, expanded.clone()).unwrap(),
        expanded
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn mixed_spacer_starts_a_repeat() {
    check_mixed_spacers(
        r"\repeat volta 2 { s4 d'4 } e'2 |",
        6,
        &[(1, 62), (3, 62), (4, 64)],
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn mixed_spacer_ends_a_repeat() {
    for skip in ["s4", r"\skip 8*2"] {
        check_mixed_spacers(
            &format!(r"\repeat volta 2 {{ c'4 {skip} }} e'2 |"),
            6,
            &[(0, 60), (2, 60), (4, 64)],
        );
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn mixed_spacer_completes_a_short_ending_before_the_next_pickup() {
    check_mixed_spacers(
        r"\partial 4 \repeat volta 2 { c'4 | d'2 s4 } \repeat volta 2 { e'4 | f'2. }",
        16,
        &[
            (0, 60),
            (1, 62),
            (4, 60),
            (5, 62),
            (8, 64),
            (9, 65),
            (12, 64),
            (13, 65),
        ],
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn mixed_spacer_at_the_end_of_the_score_keeps_its_silence() {
    check_mixed_spacers(
        r"c'2 \repeat volta 2 { d'4 s4 }",
        6,
        &[(0, 60), (2, 62), (4, 62)],
    );
}
