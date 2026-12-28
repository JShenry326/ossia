use ossia_engine::*;
use ossia_score::{
    build_index, build_layout, build_playback, parse_midi, playback_measure_bounds, MidiFile,
    ScoreLayout, SvgPage,
};
use ossia_types::{MeasureRange, ScorePlayback};
use std::{fs, path::PathBuf};

fn compile_playback(source: &str) -> (ScoreLayout, MidiFile, ScorePlayback, ScorePlayback) {
    let (layout, bytes, playback) = compile_with_midi(source);
    let midi = parse_midi(&bytes).unwrap();
    let index = build_index(source);
    let mut plain = layout.clone();
    for object in plain.pages.iter_mut().flat_map(|page| &mut page.objects) {
        object.ornament = None;
    }
    let baseline = build_playback(&index, &plain, &midi, index.source_hash.clone()).unwrap();
    (layout, midi, playback, baseline)
}

fn compile_with_midi(source: &str) -> (ScoreLayout, Vec<u8>, ScorePlayback) {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::default();
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let assets = work.path().join("assets");
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg, RenderFormat::Midi],
                point_and_click: true,
            },
            &assets,
            &context,
        )
        .unwrap();
    assert!(
        render.format_errors.is_empty(),
        "{:?}",
        render.format_errors
    );
    let svgs = render
        .pages
        .iter()
        .map(|page| {
            (
                page.page,
                fs::read_to_string(assets.join(&page.artifact.path)).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    let pages = svgs
        .iter()
        .map(|(page, svg)| SvgPage { page: *page, svg })
        .collect::<Vec<_>>();
    let bytes = fs::read(assets.join(render.midi.unwrap().path)).unwrap();
    let midi = parse_midi(&bytes).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &pages).unwrap();
    let playback = build_playback(&index, &layout, &midi, snapshot.source_hash().clone()).unwrap();
    (layout, bytes, playback)
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_sustain_and_fermata_share_the_expressive_timeline() {
    let source = r#"\version "2.26.0"
\score {
  \new Staff { \time 4/4 \tempo 4 = 60 c'4\sustainOn d'4\fermata e'4\sustainOff f'4 | }
  \layout {} \midi {}
}

"#;
    let (_, midi, playback, _) = compile_playback(source);
    assert!(midi.sustain.iter().any(|event| event.down));
    assert!(midi.sustain.iter().any(|event| !event.down));
    let first = playback.notes.iter().find(|note| note.pitch == 60).unwrap();
    assert!((first.start_seconds - 0.).abs() < 0.001);
    assert!((first.duration_seconds - 3.).abs() < 0.001, "{first:?}");
    let group = playback
        .groups
        .iter()
        .find(|group| group.pitches.contains(&60))
        .unwrap();
    assert_eq!(group.duration_seconds, Some(1.));
    let mut isolated = playback.clone();
    isolated.notes.retain(|note| note.pitch == 60);
    let audio_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ui/public/audio");
    let render = |timeline: &ScorePlayback| {
        let wav = render_wav(timeline, &audio_root, &RunContext::default()).unwrap();
        let mut reader = hound::WavReader::new(std::io::Cursor::new(wav)).unwrap();
        reader
            .samples::<i16>()
            .map(Result::unwrap)
            .collect::<Vec<_>>()
    };
    let held = render(&isolated);
    isolated.notes[0].duration_seconds = 1.;
    let released = render(&isolated);
    let window = (44_100 * 2 * 2)..(44_100 * 2 * 2 + 8_000);
    assert!(held[window.clone()].iter().any(|sample| *sample != 0));
    assert!(released[window].iter().all(|sample| *sample == 0));
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_ornament_attacks_follow_sustain_pedal() {
    let source = r#"\version "2.26.0"
\score {
  \new Staff { \time 4/4 \tempo 4 = 60 c'4\sustainOn\trill d'4\sustainOff e'2 | }
  \layout {} \midi {}
}
"#;
    let (_, _, playback, _) = compile_playback(source);
    let attacks: Vec<_> = playback
        .notes
        .iter()
        .filter(|note| note.ornament_anchor.is_some())
        .collect();
    assert!(attacks.len() > 2);
    assert!(attacks.iter().any(
        |note| note.start_seconds + note.duration_seconds > 0.9 && note.duration_seconds > 0.1
    ));
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_fermatas_hold_the_release_once_and_shift_all_voices() {
    let source = r#"\version "2.26.0"
\score {
  \new PianoStaff <<
    \new Staff {
      \tempo 4 = 60
      c'4 d'4\fermata e'4 r4\fermata |
      f'4~ f'4\fermata <g' b'>2\fermata |
    }
    \new Staff { g,2\fermata a,2 | r2 c2 | }
  >>
  \layout {} \midi {}
}
"#;
    let (layout, midi, playback, baseline) = compile_playback(source);
    let timing = |pitch| {
        let note = playback
            .notes
            .iter()
            .find(|note| note.pitch == pitch)
            .unwrap();
        (note.start_seconds, note.duration_seconds)
    };
    assert_eq!(timing(60), (0., 1.));
    assert_eq!(timing(62), (1., 3.));
    assert_eq!(timing(43), (0., 4.));
    assert_eq!(timing(64), (4., 1.));
    assert_eq!(timing(45), (4., 3.));
    assert_eq!(timing(65), (7., 3.));
    for pitch in [48, 67, 71] {
        assert_eq!(timing(pitch), (10., 4.));
    }
    assert!(playback.groups.iter().any(|group| group.pitches.is_empty()
        && group.start_seconds == Some(5.)
        && group.duration_seconds == Some(2.)));
    assert_eq!(playback.duration_seconds, 14.);
    assert_eq!(baseline.duration_seconds, 8.);
    let index = build_index(source);
    let bounds = |measure| {
        playback_measure_bounds(
            &index,
            &layout,
            &midi,
            MeasureRange {
                start: measure,
                end: measure,
            },
        )
        .unwrap()
    };
    assert_eq!(bounds(1), 0. ..7.);
    assert_eq!(bounds(2), 7. ..14.);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_fermata_on_full_measure_rest_delays_the_next_attack() {
    let source = r#"\version "2.26.0"
\score {
  \new Staff { \time 4/4 \tempo 4 = 60 c'1 | R1\fermata | d'1 | R1\fermata | }
  \layout {} \midi {}
}
"#;
    let (layout, midi, playback, _) = compile_playback(source);
    assert_eq!(playback.notes.len(), 2);
    assert_eq!(playback.notes[0].duration_seconds, 4.);
    assert_eq!(playback.notes[1].start_seconds, 12.);
    assert_eq!(playback.duration_seconds, 24.);
    assert!(playback.systems.iter().any(|span| span.measure_end == 4));
    let final_measure = MeasureRange { start: 4, end: 4 };
    assert_eq!(
        playback_measure_bounds(&build_index(source), &layout, &midi, final_measure).unwrap(),
        16. ..24.
    );
}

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
        assert!(playback
            .groups
            .iter()
            .any(|g| g.pitches.contains(&note.pitch)
                && g.start_seconds.is_some_and(|t| (t - time).abs() < 0.001)));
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
    assert!(layout.pages[0]
        .objects
        .iter()
        .any(|o| o.ornament.as_deref() == Some("tremolo,4,16")));
    let strokes = playback
        .notes
        .iter()
        .filter(|n| n.tremolo.is_some())
        .collect::<Vec<_>>();
    assert_eq!(strokes.len(), 12 + 8 + 8);
    assert_eq!(playback.notes.len(), strokes.len() + 3);
    assert_eq!(strokes[20].start_seconds, 4.);
    assert_eq!(strokes[27].start_seconds, 4.875);
    assert!(strokes
        .iter()
        .all(|n| n.start_seconds + n.duration_seconds <= 5.));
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

#[path = "native_playback_ornaments/dynamics.rs"]
mod dynamics;

#[path = "native_playback_ornaments/balance.rs"]
mod balance;
#[path = "native_playback_ornaments/pace.rs"]
mod pace;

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
        include_str!("../../../tests/fixtures/playback/sor-original.ly"),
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
        include_str!("../../../tests/fixtures/playback/violin-partita.ly"),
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
    assert!(playback
        .notes
        .iter()
        .map(|n| (n.start_seconds, n.pitch))
        .eq(expected.iter().map(|&(b, p)| (b as f64, p))));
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
