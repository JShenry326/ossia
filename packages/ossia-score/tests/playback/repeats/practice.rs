use super::*;

fn column(i: usize) -> PlaybackSystemSpan {
    PlaybackSystemSpan {
        repeat_passes: None,
        measure_start: i as u32 + 1,
        measure_end: i as u32 + 1,
        start_seconds: 0.,
        end_seconds: 0.,
        page: 1,
        system_index: 0,
        x0: i as f64 * 10.,
        x1: (i + 1) as f64 * 10.,
        y0: 10.,
        y1: 20.,
    }
}

fn grid(ticks: &[u64], lengths: &[u64]) -> Option<Vec<PlaybackSystemSpan>> {
    let mut start = 0;
    let times = lengths
        .iter()
        .enumerate()
        .map(|(i, len)| {
            let end = start + len;
            let time = MeasureTime {
                measure: i as u32 + 1,
                signature: i,
                start_tick: start,
                end_tick: end,
                start_seconds: start as f64 / 2.,
                end_seconds: end as f64 / 2.,
            };
            start = end;
            time
        })
        .collect::<Vec<_>>();
    merge_columns(
        ticks
            .iter()
            .enumerate()
            .map(|(i, t)| (*t, column(i)))
            .collect(),
        &times,
    )
}

#[test]
fn only_meter_boundaries_increment_the_measure() {
    for ticks in [&[0, 4, 8][..], &[0, 3, 4, 8], &[0, 1, 2, 3, 4, 6, 8, 9]] {
        let spans = grid(ticks, &[4, 4, 4]).unwrap();
        assert_eq!(
            spans
                .iter()
                .map(|s| (
                    s.measure_start,
                    s.measure_end,
                    s.start_seconds,
                    s.end_seconds
                ))
                .collect::<Vec<_>>(),
            [(1, 1, 0., 2.), (2, 2, 2., 4.), (3, 3, 4., 6.)]
        );
        assert_eq!(spans[0].x1, spans[1].x0);
        assert_eq!(spans[2].x1, ticks.len() as f64 * 10.);
    }
}

#[test]
fn a_pickup_and_meter_changes_keep_their_own_boundaries() {
    let spans = grid(&[0, 1, 3, 5, 6, 7, 8], &[1, 4, 3, 2]).unwrap();
    assert_eq!(
        spans.iter().map(|s| s.end_seconds).collect::<Vec<_>>(),
        [0.5, 2.5, 4., 5.]
    );
    assert_eq!(spans[0].x1, 10.);
}

#[test]
fn invalid_columns_do_not_invent_downbeats() {
    for ticks in [
        &[][..],
        &[1, 4],
        &[0, 3, 5],
        &[0, 4, 4],
        &[0, 2, 1, 4],
        &[0, 4, 8],
        &[0, 1],
    ] {
        assert!(grid(ticks, &[4, 4]).is_none(), "{ticks:?}");
    }
    assert!(grid(&[], &[]).is_none());
}

#[test]
fn a_split_measure_keeps_the_downbeat_coordinates() {
    let times = [MeasureTime {
        measure: 1,
        signature: 0,
        start_tick: 0,
        end_tick: 4,
        start_seconds: 0.,
        end_seconds: 2.,
    }];
    for (page, system_index) in [(1, 1), (2, 0)] {
        let mut next = column(1);
        next.page = page;
        next.system_index = system_index;
        let spans = merge_columns(vec![(0, column(0)), (2, next)], &times).unwrap();
        assert_eq!(
            (spans[0].page, spans[0].system_index, spans[0].x1),
            (1, 0, 10.)
        );
        assert_eq!(spans[0].end_seconds, 2.);
    }
}

#[test]
fn raw_barlines_require_matching_midi_and_printed_attacks() {
    use crate::{
        build_index, build_layout, selection_geometry, MidiDivision, MidiNote, MidiTimeSignature,
        MidiTrack, SvgPage,
    };
    let source = r"theme = { c'2 d'2 | e'1 | } \score { \new Staff \theme }";
    let index = build_index(source);
    let mut svg = String::from(r#"<svg viewBox="0 0 100 60">"#);
    for y in 20..=24 {
        svg.push_str(&format!(r#"<line x1="10" x2="90" y1="{y}" y2="{y}"/>"#));
    }
    for x in [10, 30, 50, 90] {
        svg.push_str(&format!(
            r#"<g data-ossia-kind="BarLine" data-ossia-bounds="{x} 20 {x}.2 24"/>"#
        ));
    }
    let mut notes = Vec::new();
    for (token, pitch, beat, len, x) in [
        ("c'2", 60, 0, 2, 20),
        ("d'2", 62, 2, 2, 40),
        ("e'1", 64, 4, 4, 60),
    ] {
        let start = source.find(token).unwrap();
        svg.push_str(&format!(
            r#"<g data-ossia-kind="NoteHead" data-ossia-staff="0" data-ossia-id="n{pitch}"
          data-ossia-source="{start}:{}" data-ossia-note="{pitch},{beat},4,0,1"
          data-ossia-timing="{beat},4,{len},4" data-ossia-bounds="{x} 21 {} 23"/>"#,
            start + token.len(),
            x + 2
        ));
        notes.push(MidiNote {
            note: pitch,
            time: beat * 96,
            duration: Some(len * 96),
            channel: 0,
            velocity: 80,
            duration_reason: None,
        });
    }
    svg.push_str("</svg>");
    let mut layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let geometry = selection_geometry(&index, &layout).unwrap();
    let mut midi = MidiFile {
        format: 1,
        division: MidiDivision::Ppqn {
            ticks_per_quarter: 96,
        },
        sustain: vec![],
        tempos: vec![],
        time_signatures: vec![MidiTimeSignature {
            tick: 0,
            numerator: 4,
            denominator: 4,
        }],
        tracks: vec![MidiTrack {
            track: 0,
            name: None,
            programs: vec![],
            notes,
        }],
        end_tick: 768,
    };
    let times = crate::playback::timing::measure_times(&midi, 96, 768, None).unwrap();
    let read =
        |l: &ScoreLayout, m: &MidiFile| metered_grid(&index, l, &geometry.pages, m, 96, &times);
    assert_eq!(layout.columns.len(), 2);
    assert_eq!(
        printed_bars(&index, &layout, &geometry.pages, 96, 0, true)
            .unwrap()
            .len(),
        3
    );
    let bars = read(&layout, &midi).unwrap();
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[0].x1, 50.);
    midi.tracks[0].notes[1].time += 1;
    assert!(read(&layout, &midi).is_none());
    midi.tracks[0].notes[1].time -= 1;
    layout.pages[0].systems[0].bar_xs.remove(2);
    assert!(read(&layout, &midi).is_none());
}
