use super::printed_durations;

fn durations(source: &str) -> Option<Vec<(u64, u64)>> {
    let tokens = crate::tokenize(source);
    Some(
        printed_durations(&tokens)?
            .into_iter()
            .map(|(_, _, n, d)| (n, d))
            .collect(),
    )
}

#[test]
fn control_voice_counts_written_endings_once() {
    assert_eq!(
        durations(r"{ \partial 8 \repeat volta 3 { s8 | s2.*4 } \alternative { { s2 } { s4. } } }"),
        Some(vec![(1, 8), (3, 1), (1, 2), (3, 8)])
    );
}

#[test]
fn control_voice_uses_exact_scaled_and_inherited_lengths() {
    assert_eq!(
        durations(r"{ s4*3/2 s \skip 8*5 \tuplet 3/2 { s4 s s } }"),
        Some(vec![(3, 8), (3, 8), (5, 8), (1, 6), (1, 6), (1, 6)])
    );
}

#[test]
fn printed_order_rejects_parallel_and_invalid_music() {
    for source in [r"{ << { s1 } { s1 } >> }", r"{ s4*1/0 }", r"{ s1* }"] {
        assert_eq!(durations(source), None, "{source}");
    }
}

#[test]
fn mixed_voice_counts_spacers_notes_chords_and_rests_in_order() {
    assert_eq!(
        durations(r"{ s8 c'8 <d' f'>4 r4 \skip 8*2 }"),
        Some(vec![(1, 8), (1, 8), (1, 4), (1, 4), (1, 4)])
    );
}
