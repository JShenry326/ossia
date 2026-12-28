use super::*;
use crate::MidiTimeSignature;

fn midi(signatures: &[(u64, u8, u32)]) -> MidiFile {
    MidiFile {
        sustain: vec![],
        end_tick: 0,
        format: 1,
        division: MidiDivision::Ppqn {
            ticks_per_quarter: 384,
        },
        tracks: vec![],
        time_signatures: signatures
            .iter()
            .map(|&(tick, numerator, denominator)| MidiTimeSignature {
                tick,
                numerator,
                denominator,
            })
            .collect(),
        tempos: vec![],
    }
}

#[test]
fn grace_meter_change_repeated_at_barline_keeps_measure_boundaries() {
    let score = midi(&[(0, 3, 4), (4564, 2, 4), (4608, 2, 4)]);
    let times = measure_times(&score, 384, 5376, None).unwrap();
    assert_eq!(times.len(), 5);
    assert_eq!(times[3].end_seconds, 6.0);
    assert_eq!(times[4].start_seconds, 6.0);
    assert_eq!(times[4].end_seconds, 7.0);
}

#[test]
fn ambiguous_mid_measure_meter_change_is_not_assumed_to_be_a_grace() {
    for signatures in [
        vec![(0, 3, 4), (4564, 2, 4)],
        vec![(0, 3, 4), (4564, 2, 4), (4608, 4, 4)],
        vec![(0, 3, 4), (4564, 2, 4), (4609, 2, 4)],
    ] {
        assert!(measure_times(&midi(&signatures), 384, 5376, None).is_none());
    }
}

#[test]
fn silent_count_in_uses_the_written_meter_at_the_first_beat() {
    let source = r"\new Devnull { \grace { s4*1250/225 } s1 }";
    let score = midi(&[(0, 4, 4), (480, 3, 4), (1632, 2, 4)]);
    let first = first_measure(source, &score, 384, lead_in_ticks(source, 384));
    let times = measure_times(&score, 384, 2400, first).unwrap();
    assert_eq!(times.len(), 2);
    assert_eq!(times[0].start_seconds, 0.);
    assert_eq!(times[1].start_seconds, 2.125);
    assert_eq!(times[1].end_seconds, 3.125);
}

#[test]
fn scaled_pickups_and_silent_skips_have_distinct_durations() {
    assert_eq!(pickup_ticks(r"\partial 32*12", 384), Some(576));
    assert_eq!(pickup_ticks(r"\partial 4*2/3", 384), Some(256));
    assert_eq!(pickup_ticks(r"\partial 32*0", 384), None);
    assert_eq!(pickup_ticks(r"\partial 32*4 \partial 32*8", 384), None);
    assert_eq!(
        lead_in_ticks(r"\new Staff { \grace { s4*1000/225 } c' }", 384),
        0
    );
    assert_eq!(
        lead_in_ticks(r"% \new Devnull { \grace { s4*1000/225 } s1 }", 384),
        0
    );
}

#[test]
fn pulses_follow_changes_in_meter_and_tempo() {
    let mut score = midi(&[(0, 3, 4), (1152, 6, 8), (2304, 5, 8)]);
    score.tempos.push(crate::MidiTempo {
        tick: 384,
        microseconds_per_quarter: 1_000_000,
    });
    let bars = measure_times(&score, 384, 3264, None).unwrap();
    let pulses = beats(&bars, &score, 384, None, &Default::default());
    assert_eq!(pulses.len(), 10);
    assert_eq!(pulses[0].bpm, 120.);
    assert_eq!(pulses[1].bpm, 60.);
    assert_eq!(pulses[3].start_seconds, 2.5);
    assert!(pulses[3].dotted);
    assert_eq!(pulses[4].bpm, 40.);
    assert_eq!(pulses[4].start_seconds, 4.);
    assert_eq!(pulses[5].index, 0);
    assert_eq!(pulses[5].count, 5);
}

#[test]
fn fractional_pickup_excludes_silent_lead_and_preserves_downbeat() {
    let score = midi(&[(0, 4, 4)]);
    let first = Some(crate::FirstMeasure {
        length: 576 + 48,
        signature_index: 0,
        lead_in: 48,
    });
    let bars = measure_times(&score, 384, 2160, first).unwrap();
    let pulses = beats(&bars, &score, 384, first, &Default::default());
    assert_eq!(pulses.len(), 5);
    assert_eq!(pulses[0].index, 3);
    assert_eq!(pulses[0].start_seconds, 0.3125);
    assert_eq!(pulses[1].index, 0);
}

#[test]
fn only_initial_partials_set_the_pickup() {
    for source in [
        r"{ c'1 \partial 2 d'2 }",
        r"{ r1 | \partial 4 r4 }",
        r#"{ << { c'1 } { e'1 } >> \bar "|" \partial 2 r2 }"#,
    ] {
        assert_eq!(pickup_ticks(source, 384), None, "{source}");
    }
    for source in [
        r#"{ \key c \major \partial 4 c'4 | d'1 \partial 2 r2 }"#,
        r"<< \new Staff { r4 } \new Staff { \partial 4 c'4 } >>",
        r"music = { \repeat volta 2 { \partial 4 c'4 } }",
    ] {
        assert_eq!(pickup_ticks(source, 384), Some(384), "{source}");
    }
}

#[test]
fn grace_music_does_not_advance_the_pickup_clock() {
    for grace in [
        r"\grace { d'16 }",
        r"\acciaccatura d'16",
        r"\appoggiatura { <d' e'>16 }",
        r"\slashedGrace { d'16 }",
    ] {
        let source = format!(r"\score {{ \new Staff {{ {grace} \partial 4 c'4 | d'1 }} }}");
        assert_eq!(pickup_ticks(&source, 384), Some(384), "{source}");
    }
}

#[test]
fn pickup_follows_the_played_sequence_of_references() {
    for source in [
        r"intro = { c'1 } \score { \new Staff { \intro \partial 2 d'2 } }",
        r"intro = { r1 } middle = { \intro } \score { { \middle \partial 4 d'4 } }",
        r"intro = { c'1 } tail = { \partial 4 d'4 } \score { { \intro \tail } }",
        r"unused = { \partial 8 d'8 } \score { { c'1 } }",
    ] {
        assert_eq!(pickup_ticks(source, 384), None, "{source}");
    }
    let source = r"intro = { \partial 8 c'8 } main = { \intro d'1 } \score { \new Staff \main }";
    assert_eq!(pickup_ticks(source, 384), Some(192));
}

#[test]
fn pitch_arguments_and_parallel_pickups_preserve_the_initial_clock() {
    for prefix in [
        r"\key d \major",
        r"\transpose c d",
        r"\relative c'",
        r"\fixed c'",
    ] {
        let source = format!(r"{prefix} {{ \partial 8. c'8. }}");
        assert_eq!(pickup_ticks(&source, 384), Some(288), "{source}");
    }
    for (duration, expected) in [("4", Some(384)), ("2", None)] {
        let source = format!(r"<< {{ \partial 4 c'4 }} {{ \partial {duration} d'{duration} }} >>");
        assert_eq!(pickup_ticks(&source, 384), expected);
    }
    for duration in ["0", "8*1/0", "8*18446744073709551615", "32*1/13"] {
        assert_eq!(pickup_ticks(&format!(r"\partial {duration}"), 384), None);
    }
}

#[test]
fn incomplete_last_bar_keeps_the_downbeat_without_padding_playback() {
    let mut file = midi(&[(0, 4, 4)]);
    file.end_tick = 6 * 384;
    let index = crate::build_index(r"\score { { c'1 \partial 2 d'2 } }");
    let svg = r#"<svg viewBox="0 0 100 60">
      <g data-ossia-kind="NoteHead" data-ossia-id="d" data-ossia-staff="0"
         data-ossia-note="62,1,1,0,1" data-ossia-timing="1,1,1,2" data-ossia-bounds="20 10 22 12"/>
    </svg>"#;
    let layout = crate::build_layout(&index, &[crate::SvgPage { page: 1, svg }]).unwrap();
    file.tracks.push(crate::MidiTrack {
        track: 0,
        name: None,
        programs: vec![],
        notes: vec![crate::MidiNote {
            velocity: 80,
            note: 62,
            time: 4 * 384,
            channel: 0,
            duration: Some(2 * 384),
            duration_reason: None,
        }],
    });
    let timeline =
        |file: &MidiFile| super::super::PerformanceTiming::new(&index, &layout, file, 384).times;
    let times = timeline(&file);
    assert_eq!(times[1].end_seconds, 3.);
    let pulses = beats(&times, &file, 384, None, &super::super::Clock::default());
    assert_eq!(pulses[4].index, 0);
    file.tracks[0].notes[0].note = 63;
    assert_eq!(timeline(&file)[1].end_seconds, 4.);
    file.tracks[0].notes[0].note = 62;
    file.end_tick = 8 * 384;
    assert_eq!(timeline(&file)[1].end_seconds, 4.);
}

#[test]
fn simultaneous_named_music_preserves_pickups_and_rejects_conflicts() {
    let defs = r"upper = { \partial 4 c'4 } lower = { r4 } other = { \partial 8 d'8 }";
    for body in [
        r"<< \upper \lower >>",
        r"<< \lower \upper >>",
        r"<< \new Staff \upper \new Staff \lower >>",
    ] {
        assert_eq!(
            pickup_ticks(&format!(r"{defs} \score {{ {body} }}"), 384),
            Some(384),
            "{body}"
        );
    }
    assert_eq!(
        pickup_ticks(&format!(r"{defs} \score {{ << \upper \other >> }}"), 384),
        None
    );
}

#[test]
fn skip_command_advances_the_clock_like_a_spacer_rest() {
    for source in [
        r"{ \skip 1 \partial 2 c'2 }",
        r"intro = { \skip 1 } \score { \new Staff { \intro \partial 2 c'2 } }",
        r"{ s1 \partial 2 c'2 }",
    ] {
        assert_eq!(pickup_ticks(source, 384), None, "{source}");
    }
}
