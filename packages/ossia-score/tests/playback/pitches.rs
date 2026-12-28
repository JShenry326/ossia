use super::*;

#[test]
fn safe_stem_direction_aliases_do_not_discard_pitch_events() {
    let source = r#"
D = \tweak Stem.direction #DOWN \etc
U = \tweak Stem.direction #UP \etc
Music = \relative c' { \U c4 \D d4 \U <e g>4 }
\score { \new Staff \Music }
"#;
    let report = analyze_source(source);
    assert_ne!(report.status, ossia_types::AnalysisStatus::Unavailable);
    assert_eq!(
        report
            .events
            .iter()
            .flat_map(|event| event.pitches.clone())
            .collect::<Vec<_>>(),
        vec![60, 62, 64, 67]
    );
}

#[test]
fn inline_tweaks_do_not_discard_pitch_events() {
    let source = r#"
Music = \relative c' {
  \tweak Y-offset #1.0 c4
  \tweak direction #UP d4
  \tweak Stem.direction #DOWN <e g>4
}
\score { \new Staff \Music }
"#;
    let report = analyze_source(source);
    assert_ne!(report.status, ossia_types::AnalysisStatus::Unavailable);
    assert_eq!(
        report
            .events
            .iter()
            .flat_map(|event| event.pitches.clone())
            .collect::<Vec<_>>(),
        vec![60, 62, 64, 67]
    );
}

#[test]
fn unbraced_custom_markup_arguments_keep_following_relative_notes() {
    let source = r#"
D = \tweak Stem.direction #DOWN \etc
U = \tweak Stem.direction #UP \etc
Music = \relative a'' {
  \clef "treble" \numericTimeSignature \time 4/4 \key a \minor \break \mark
  \markup \square A a2.. -\markup "dolce, con pedale" -\markup "96 BPM" -\markup
  \bold Andante -\p d8 | % 1
  a2.. e'8 | % 2
}
\score { \new Staff \Music \layout {} \midi {} }
"#;
    let index = build_index(source);
    let voice = index.voice("Music").unwrap();
    let result = resolve_pitches(source, voice.music_span).unwrap();
    assert_eq!(result.unsupported, None);
    assert_eq!(
        result
            .events
            .iter()
            .map(|event| (event.raw.as_str(), event.pitches.clone()))
            .collect::<Vec<_>>(),
        vec![
            ("a2..", vec![81]),
            ("d8", vec![86]),
            ("a2..", vec![81]),
            ("e'8", vec![88]),
        ]
    );
}

#[test]
fn vowel_flat_note_names_lower_pitch_in_relative_music() {
    let source = r#"
Music = \relative as'' { as16 es16 bes'16 es,16 | }
\score { \new Staff \Music \layout {} \midi {} }
"#;
    let index = build_index(source);
    let voice = index.voice("Music").unwrap();
    let result = resolve_pitches(source, voice.music_span).unwrap();
    assert_eq!(result.unsupported, None);
    assert_eq!(
        result
            .events
            .iter()
            .map(|event| (event.raw.as_str(), event.pitches.clone()))
            .collect::<Vec<_>>(),
        vec![
            ("as16", vec![80]),
            ("es16", vec![75]),
            ("bes'16", vec![82]),
            ("es,16", vec![75]),
        ]
    );
}

#[test]
fn guitar_fretboard_include_keeps_pitch_events() {
    let source = r#"
\include "predefined-guitar-fretboards.ly"
Music = { <c' e' g'>1 | }
\score { \new Staff \Music \layout {} \midi {} }
"#;
    let index = build_index(source);
    let voice = index.voice("Music").unwrap();
    let resolved = resolve_pitches(source, voice.music_span).unwrap();
    assert_eq!(resolved.unsupported, None);
    assert_eq!(resolved.events.len(), 1);
    assert_eq!(resolved.events[0].pitches, vec![60, 64, 67]);
}

#[test]
fn technical_note_commands_keep_the_measure_index() {
    let source = r#"
music = {
  \deadNotesOn c'4\harmonic d'4\glissando e'4 \revert TabStaff.Tie.stencil f'4 |
  g'1 |
  \deadNotesOff
}
\score { \new TabStaff \music \layout {} \midi {} }
"#;
    let index = build_index(source);
    assert_eq!(index.max_measures, 2, "{:?}", index.reason);
    assert_eq!(index.voices[0].measures.len(), 2);
}
