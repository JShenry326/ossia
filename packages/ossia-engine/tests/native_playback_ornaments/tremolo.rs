use super::compile_playback;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_tremolo() {
    let (layout, _, playback, _) = compile_playback(
        r#"\version "2.27.6"
music = { \tempo 4 = 60 \repeat tremolo 4 { <c' e'>16 g'16 } \repeat tremolo 8 a'16 | b'4:32 c''4 d''4 e''4 | }
\score { \music \layout {} }
\score { \unfoldRepeats \music \midi {} }
"#,
    );
    assert!(
        layout.pages[0]
            .objects
            .iter()
            .any(|o| o.ornament.as_deref() == Some("tremolo,4,16"))
    );
    let strokes = playback
        .notes
        .iter()
        .filter(|n| n.tremolo.is_some())
        .collect::<Vec<_>>();
    assert_eq!(strokes.len(), 12 + 8 + 8);
    assert_eq!(playback.notes.len(), strokes.len() + 3);
    assert_eq!(strokes[20].start_seconds, 4.);
    assert_eq!(strokes[27].start_seconds, 4.875);
    assert!(
        strokes
            .iter()
            .all(|n| n.start_seconds + n.duration_seconds <= 5.)
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_tremolo_default_midi() {
    let (_, _, playback, _) = compile_playback(
        r#"\version "2.27.6"
\score { { \tempo 4 = 120 \repeat tremolo 4 { d'32 f'32 } \repeat tremolo 8 g'32 a'2 } \layout {} \midi {} }
"#,
    );
    assert_eq!(
        playback
            .notes
            .iter()
            .filter(|n| n.tremolo.is_some())
            .count(),
        16,
        "{:?}",
        playback.notes
    );
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_tremolo_is_not_inferred_from_fast_notes() {
    let (_, _, playback, baseline) = compile_playback(
        r#"\version "2.27.6"
music = { \tempo 4 = 160 c'32[ e' c' e' c' e' c' e'] \repeat tremolo 4 { c'32 e'32 } r2 }
\score { \music \layout {} }
\score { \unfoldRepeats \music \midi {} }
"#,
    );
    assert!(baseline.notes.iter().all(|n| n.tremolo.is_none()));
    assert_eq!(playback.notes.len(), 16);
    assert!(playback.notes[..8].iter().all(|n| n.tremolo.is_none()));
    assert!(playback.notes[8..].iter().all(|n| n.tremolo.is_some()));
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_tremolo_pedal_continuity_and_arpeggio() {
    let (_, _, playback, _) = compile_playback(
        r#"\version "2.27.6"
music = { \tempo 4 = 110 << { \repeat tremolo 8 { d'32 f'32 } \repeat tremolo 8 { d'32 f'32 } } { s1\sustainOn } >>
 \repeat tremolo 8 { <f' a' c''>32\arpeggio\sustainOff f'32 } r2 }
\score { \music \layout {} }
\score { \unfoldRepeats \music \midi {} }
"#,
    );
    let n = &playback.notes;
    assert_eq!(n.len(), 64);
    assert!(n[0].tremolo.unwrap().gain > n[2].tremolo.unwrap().gain);
    assert!(n[16].tremolo.unwrap().offset_seconds > 0.);
    assert!(n[32].start_seconds < n[33].start_seconds && n[33].start_seconds < n[34].start_seconds);
    assert!(n[32].duration_seconds > n[36].duration_seconds);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_tremolo_releases_at_pedal_lift_and_keeps_crescendo() {
    let (_, _, playback, _) = compile_playback(
        r#"\version "2.27.6"
music = { \tempo 4 = 120 << { \repeat tremolo 16 { f'32 a'32 } }
  { s4\sustainOn\p\< s2.\sustainOff } >> g'1\f }
\score { \music \layout {} }
\score { \unfoldRepeats \music \midi {} }
"#,
    );
    let n = &playback.notes;
    assert_eq!(n.len(), 33);
    assert!((n[0].duration_seconds - 0.5).abs() < 0.001);
    assert!(n[2].tremolo.unwrap().offset_seconds > 0.);
    assert_eq!(n[8].tremolo.unwrap().offset_seconds, 0.);
    assert!(n[8].tremolo.unwrap().gain < n[30].tremolo.unwrap().gain);
    assert!(n[32].tremolo.is_none());
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_tremolo_leaves_other_instruments_alone() {
    let (_, _, playback, baseline) = compile_playback(
        r#"\version "2.27.6"
music = \new Staff \with { midiInstrument = "violin" } { \repeat tremolo 8 { a'32 b'32 } r2 }
\score { \music \layout {} }
\score { \unfoldRepeats \music \midi {} }
"#,
    );
    assert_eq!(playback.notes.len(), 16);
    assert_eq!(playback.notes, baseline.notes);
}
