use super::compile_playback;

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_graces_distinguish_long_and_slashed_notation() {
    let source = r#"\version "2.26.0"
\score {
  \new Staff {
    \time 4/4 \tempo 4 = 60
    c'4 \appoggiatura d'16 e'4 \acciaccatura f'16 g'4 \slashedGrace a'16 b'4 |
    \appoggiatura b'4 c''4. r8 \appoggiatura { d''16 e''16 } f''4~ f''8 \afterGrace g''8 { a''16 } |
    \grace b''16 c'''1 |
  }
  \layout {} \midi {}
}
"#;
    let (layout, _, playback, baseline) = compile_playback(source);
    let grace_kinds = layout.pages[0]
        .objects
        .iter()
        .filter(|object| object.note.is_some() && !object.hit_only)
        .filter_map(|object| object.ornament.as_deref())
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(grace_kinds, ["appoggiatura", "acciaccatura"].into());
    let actual_note = |pitch| {
        playback
            .notes
            .iter()
            .find(|note| note.pitch == pitch)
            .unwrap()
    };
    for (pitch, start, duration) in [
        (60, 0., 1.),
        (62, 1., 0.25),
        (72, 5., 0.5),
        (74, 6., 0.25),
        (76, 6.25, 0.25),
        (77, 6.5, 1.),
    ] {
        let note = actual_note(pitch);
        assert_eq!(
            (note.start_seconds, note.duration_seconds),
            (start, duration)
        );
    }
    for pitch in [65, 69, 81, 83, 84] {
        let note = actual_note(pitch);
        let original = baseline
            .notes
            .iter()
            .find(|note| note.pitch == pitch)
            .unwrap();
        assert_eq!(
            (note.start_seconds, note.duration_seconds),
            (original.start_seconds, original.duration_seconds)
        );
        assert_eq!(note.ornament_anchor.is_some(), [65, 69].contains(&pitch));
    }
    for note in playback
        .notes
        .iter()
        .filter(|note| note.ornament_anchor.is_some())
    {
        assert!(playback.groups.iter().any(|group| {
            group
                .element_ids
                .contains(note.ornament_anchor.as_ref().unwrap())
                && group.pitches.contains(&note.pitch)
                && group.start_seconds == Some(note.start_seconds)
                && group.duration_seconds == Some(note.duration_seconds)
        }));
    }
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_leading_appoggiatura_and_parallel_voice_share_the_beat() {
    let source = r#"\version "2.26.0"
\score {
  \new PianoStaff <<
    \new Staff { \tempo 4 = 60 \appoggiatura d'16 e'4 c' \appoggiatura d'16 e' e' }
    \new Staff { b4 b b b }
  >>
  \layout {} \midi {}
}
"#;
    let (_, _, playback, baseline) = compile_playback(source);
    let bass = |notes: &[ossia_types::PlaybackNote]| {
        notes
            .iter()
            .filter(|note| note.pitch == 59)
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(bass(&playback.notes), bass(&baseline.notes));
    let first_beat = bass(&playback.notes)[0].start_seconds;
    let grace = playback.notes.iter().find(|note| note.pitch == 62).unwrap();
    let principal = playback.notes.iter().find(|note| note.pitch == 64).unwrap();
    assert!((grace.duration_seconds - 0.25).abs() < 1e-9);
    assert_eq!(grace.start_seconds, first_beat);
    assert_eq!(principal.start_seconds, first_beat + 0.25);
    let first_group = playback
        .groups
        .iter()
        .find(|group| group.start_seconds == Some(first_beat))
        .unwrap();
    assert_eq!(first_group.pitches, [62]);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn parallel_appoggiaturas_visit_the_shared_column_at_the_first_resolution() {
    let source = r#"\version "2.27.6"
\score {
  \new PianoStaff <<
    \new Staff { \tempo 4 = 60 c'4 \appoggiatura d'8 e'4 g'2 }
    \new Staff { c4 \appoggiatura d16 e8 f8 g2 }
  >>
  \layout {} \midi {}
}
"#;
    let (_, _, playback, _) = compile_playback(source);
    let starts = playback
        .columns
        .unwrap()
        .into_iter()
        .map(|column| column.start_seconds)
        .collect::<Vec<_>>();
    assert_eq!(starts, [0., 1., 1.25, 1.5, 2.]);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_plain_leading_graces_share_the_midi_origin_with_all_voices() {
    for grace in ["d'8", "e'16 f'16 g'16"] {
        let source = format!(
            r#"\version "2.27.6"
\score {{
  \new PianoStaff <<
    \new Staff {{ \grace {{ {grace} }} c'4 d'4 e'2 }}
    \new Staff {{ r4 c4 d2 }}
  >>
  \layout {{}} \midi {{ \tempo 4 = 100 }}
}}"#
        );
        let (_, _, playback, _) = compile_playback(&source);
        let principal = playback.notes.iter().find(|n| n.pitch == 60).unwrap();
        assert_eq!(
            playback.beats.as_ref().unwrap()[0].start_seconds,
            principal.start_seconds
        );
        let columns = playback.columns.unwrap();
        for note in &playback.notes {
            assert!(
                columns
                    .iter()
                    .any(|column| (column.start_seconds - note.start_seconds).abs() < 0.001),
                "{grace} at {} {columns:?}",
                note.start_seconds
            );
        }
    }
}
