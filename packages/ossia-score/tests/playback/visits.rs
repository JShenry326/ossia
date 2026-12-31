use super::*;

#[test]
fn nested_repeats_revisit_the_same_heads_in_performance_order() {
    let source = r"music = { \time 4/4 \repeat volta 2 { c'4 d'4 e'4 f'4 | \repeat volta 2 { g'4 a'4 b'4 c''4 | } } } \score { \new Staff \music }";
    let playback = two_bar_playback(source, &[0, 1, 1, 0, 1, 1]);
    assert_eq!(
        playback
            .systems
            .iter()
            .map(|s| s.measure_start)
            .collect::<Vec<_>>(),
        [1, 2, 2, 1, 2, 2]
    );
    let rounds = playback
        .systems
        .iter()
        .map(|span| {
            span.repeat_passes
                .as_ref()
                .unwrap()
                .iter()
                .map(|section| (section.start_measure, section.pass, section.count))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_eq!(rounds[2], [(1, 1, 2), (2, 2, 2)]);
    assert_eq!(rounds[3], [(1, 2, 2)]);
    assert_eq!(rounds[4], [(1, 2, 2), (2, 1, 2)]);
    assert_eq!(playback.groups.len(), 24);
    for (i, group) in playback.groups.iter().enumerate() {
        assert_eq!(group.start_seconds, Some(i as f64 / 2.));
        assert!(!group.element_ids.is_empty());
        assert_eq!(group.element_ids, playback.groups[i % 12].element_ids);
    }
}

#[test]
fn a_different_midi_sequence_with_the_same_length_does_not_trigger_repeats() {
    let source = r"music = { \repeat volta 2 { c'4 d'4 e'4 f'4 | g'4 a'4 b'4 c''4 | } } \score { \new Staff \music }";
    let playback = two_bar_playback(source, &[0, 1, 1, 0]);
    assert_eq!(playback.systems.len(), 2);
    assert_eq!(playback.notes.len(), 16);
}

#[test]
fn repeated_heads_follow_the_tempo_of_each_visit() {
    let source = r"music = { \repeat volta 2 { c'4 d'4 e'4 f'4 | g'4 a'4 b'4 c''4 | } } \score { \new Staff \music }";
    let playback = two_bar_fixture(source, &[0, 1, 0, 1], |midi| {
        midi.tempos.push(MidiTempo {
            tick: 480 * 8,
            microseconds_per_quarter: 250_000,
        });
    });
    assert_eq!(playback.systems[3].start_seconds, 5.);
    assert_eq!(playback.duration_seconds, 6.);
    let columns = playback.columns.as_ref().unwrap();
    assert_eq!(columns.len(), 16);
    assert_eq!(columns[15].element_id, columns[7].element_id);
    assert_eq!(columns[15].start_seconds, 5.75);
    assert_eq!(playback.groups[15].start_seconds, Some(5.75));
    assert_eq!(playback.groups[15].duration_seconds, Some(0.25));
    assert_eq!(
        playback.groups[15].element_ids,
        playback.groups[7].element_ids
    );
}

#[test]
fn unfolded_midi_maps_implicit_measures_on_every_pass() {
    let source = r"music = { \repeat volta 2 { c'4 d'4 e'4 f'4 g'4 a'4 b'4 c''4 } } \score { \new Staff \music }";
    let playback = two_bar_playback(source, &[0, 1, 0, 1]);
    assert_eq!(playback.systems.len(), 4);
    assert_eq!(playback.groups.len(), 16);
    assert_eq!(
        playback.systems[2].repeat_passes.as_ref().unwrap()[0].pass,
        2
    );
}

#[test]
fn folded_midi_repeats_implicit_bars_with_their_own_tempo_and_beats() {
    let source = r"music = { \repeat volta 3 { c'4 d'4 e'4 f'4 g'4 a'4 b'4 c''4 } } \score { \new Staff \music }";
    let playback = two_bar_fixture(source, &[0, 1], |midi| {
        midi.tempos.push(MidiTempo {
            tick: 1920,
            microseconds_per_quarter: 250_000,
        });
    });
    assert_eq!(playback.duration_seconds, 9.);
    assert_eq!(playback.notes.len(), 24);
    assert_eq!(playback.groups.len(), 24);
    assert_eq!(playback.beats.unwrap().len(), 24);
    for (i, span) in playback.systems.iter().enumerate() {
        assert_eq!(span.measure_start, 1 + (i % 2) as u32);
        assert_eq!(span.repeat_passes.as_ref().unwrap()[0].pass, i / 2 + 1);
        assert_eq!(span.start_seconds, (i / 2 * 3 + i % 2 * 2) as f64);
        assert_eq!(
            playback.groups[4 * i].start_seconds,
            Some(span.start_seconds)
        );
        assert_eq!(playback.notes[4 * i].start_seconds, span.start_seconds);
    }
}

#[test]
fn folded_midi_and_unfolded_midi_play_the_same_nested_sequence() {
    let source = r"music = { \repeat volta 2 { c'4 d'4 e'4 f'4 | \repeat volta 2 { g'4 a'4 b'4 c''4 | } } } \score { \new Staff \music }";
    let folded = two_bar_playback(source, &[0, 1]);
    let unfolded = two_bar_playback(source, &[0, 1, 1, 0, 1, 1]);
    assert_eq!(folded.columns.as_ref().unwrap().len(), 24);
    assert_eq!(folded.columns, unfolded.columns);
    assert_eq!(folded.systems, unfolded.systems);
    assert_eq!(folded.groups, unfolded.groups);
    assert_eq!(folded.notes, unfolded.notes);
    assert_eq!(folded.beats, unfolded.beats);
}

#[test]
fn folded_midi_closes_the_pedal_at_a_jump_but_keeps_it_into_the_coda() {
    let source = r"music = { \repeat volta 2 { c'4 d'4 e'4 f'4 | } g'4 a'4 b'4 c''4 } \score { \new Staff \music }";
    let playback = two_bar_fixture(source, &[0, 1], |midi| {
        midi.sustain = vec![
            MidiSustain {
                time: 1440,
                channel: 0,
                down: true,
            },
            MidiSustain {
                time: 2400,
                channel: 0,
                down: false,
            },
        ];
    });
    assert_eq!(playback.systems.len(), 3);
    assert_eq!(playback.notes[3].duration_seconds, 0.5);
    assert_eq!(playback.notes[7].duration_seconds, 1.);
    assert_eq!(playback.notes[8].start_seconds, 4.);
    assert_eq!(playback.systems[2].repeat_passes, None);
}

#[test]
fn matching_attacks_in_two_printed_bars_do_not_imply_unfolded_midi() {
    let source = r"music = { \repeat volta 2 { c'4 d'4 e'4 f'4 g'4 a'4 b'4 c''4 } } \score { \new Staff \music }";
    let playback = two_bar_playback(source, &[0, 0]);
    assert_eq!(playback.systems.len(), 4);
    assert_eq!(playback.systems[1].measure_start, 2);
}

#[test]
fn unfolded_midi_realizes_ornaments_and_holds_on_each_visit() {
    let source = r"music = { \repeat volta 2 { c'4\mordent d'4 e'4 f'4\fermata | } g'4 a'4 b'4 c''4 } \score { \new Staff \music }";
    let playback = two_bar_playback(source, &[0, 0, 1]);
    assert_eq!(playback.duration_seconds, 7.);
    assert_eq!(playback.systems[2].start_seconds, 5.);
    let columns = playback.columns.as_ref().unwrap();
    assert_eq!(columns.len(), 12);
    assert_eq!(columns[4].start_seconds, 2.5);
    assert_eq!(columns[8].start_seconds, 5.);
    for start in [0., 2.5] {
        let attacks = playback
            .notes
            .iter()
            .filter(|note| note.start_seconds >= start && note.start_seconds < start + 0.5);
        assert_eq!(attacks.map(|n| n.pitch).collect::<Vec<_>>(), [60, 58, 60]);
    }
}

#[test]
fn unfolded_sections_follow_engraved_ticks_without_a_measure_grid() {
    let source = r"music = { c'4 \repeat volta 2 { d'4 e'4 } \alternative { \volta 1 { f'4 } \volta 2 { g'4 } } a'4 b'4 c''4 } \score { \new Staff \music }";
    let playback = two_bar_fixture(source, &[0, 1, 1], |midi| {
        midi.time_signatures.push(MidiTimeSignature {
            tick: 9 * 480,
            numerator: 3,
            denominator: 4,
        });
        let track = &mut midi.tracks[0];
        track.notes.drain(4..6);
        for (i, (note, pitch)) in track
            .notes
            .iter_mut()
            .zip([60, 62, 64, 65, 62, 64, 67, 69, 71, 72])
            .enumerate()
        {
            note.note = pitch;
            note.time = i as u64 * 480;
        }
        midi.end_tick = 4800;
    });
    assert!(playback.systems.is_empty());
    assert_eq!(playback.groups.len(), 10);
    assert_eq!(
        playback.groups[1].element_ids,
        playback.groups[4].element_ids
    );
    for (group, note) in playback.groups.iter().zip(&playback.notes) {
        assert_eq!(group.start_seconds, Some(note.start_seconds));
        assert_eq!(group.pitches, [note.pitch]);
    }
}

#[test]
fn engraved_bars_keep_loop_visits_and_beats_through_an_irregular_meter_change() {
    let source = r"music = { \repeat volta 2 { c'4 d'4 e'4 f'4 } g'4 a'4 \time 2/4 b'4 c''4 } \score { \new Staff \music }";
    let playback = two_bar_fixture(source, &[0, 0, 1], |midi| {
        midi.time_signatures.push(MidiTimeSignature {
            tick: 4800,
            numerator: 2,
            denominator: 4,
        });
    });
    assert_eq!(
        playback
            .systems
            .iter()
            .map(|s| (s.measure_start, s.start_seconds, s.end_seconds))
            .collect::<Vec<_>>(),
        [(1, 0., 2.), (1, 2., 4.), (2, 4., 6.)]
    );
    assert_eq!(
        playback.systems[1].repeat_passes.as_ref().unwrap()[0].pass,
        2
    );
    let beats = playback.beats.unwrap();
    assert_eq!(beats.len(), 12);
    assert_eq!(
        (beats[10].start_seconds, beats[10].count, beats[10].index),
        (5., 2, 0)
    );
}

#[test]
fn folded_repeats_keep_practice_timing_only_for_verified_written_attacks() {
    let source = r"music = { \repeat volta 2 { c'4 d'4 e'4 f'4 } g'4 a'4 \time 2/4 b'4 c''4 } \score { \new Staff \music }";
    let play = |change: fn(&mut MidiFile)| {
        two_bar_fixture(source, &[0, 1], |midi| {
            midi.time_signatures.push(MidiTimeSignature {
                tick: 2880,
                numerator: 2,
                denominator: 4,
            });
            change(midi);
        })
    };
    let playback = play(|_| {});
    assert_eq!(playback.systems.len(), 3);
    assert_eq!(
        playback.systems[1].repeat_passes.as_ref().unwrap()[0].pass,
        2
    );
    assert_eq!(playback.systems[2].start_seconds, 4.);
    assert_eq!(playback.systems[2].end_seconds, 6.);
    assert_eq!(playback.notes.len(), 12);
    let beats = playback.beats.unwrap();
    assert_eq!(beats.len(), 12);
    assert_eq!(
        (beats[10].start_seconds, beats[10].count, beats[10].index),
        (5., 2, 0)
    );

    for mismatched in [
        play(|midi| midi.tracks[0].notes[4].note = 60),
        play(|midi| midi.tracks[0].notes[4].time += 1),
        play(|midi| midi.end_tick += 480),
    ] {
        assert!(mismatched.systems.is_empty());
        assert!(mismatched.beats.is_none());
    }
}

#[test]
fn plain_engraved_bars_keep_loop_bounds_when_the_last_meter_is_short() {
    let source =
        r"music = { c'4 d'4 e'4 f'4 | g'4 a'4 b'4 \time 3/4 c''4 } \score { \new Staff \music }";
    let playback = two_bar_fixture(source, &[0, 1], |midi| {
        midi.time_signatures.push(MidiTimeSignature {
            tick: 3360,
            numerator: 3,
            denominator: 4,
        });
    });
    assert_eq!(playback.systems.len(), 2);
    assert_eq!(playback.systems[1].end_seconds, 4.);
    assert_eq!(playback.beats.unwrap().len(), 8);
}
