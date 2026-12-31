use super::*;
use crate::{SvgPage, build_index, build_layout};
use ossia_types::PlaybackSystemSpan;

fn grid() -> (Vec<MeasureTime>, Vec<PlaybackSystemSpan>) {
    let times = (0..4)
        .map(|i| MeasureTime {
            measure: i as u32 + 1,
            start_tick: i * 384,
            end_tick: (i + 1) * 384,
            signature: 0,
            start_seconds: i as f64 * 2.,
            end_seconds: (i + 1) as f64 * 2.,
        })
        .collect::<Vec<_>>();
    let spans = times
        .iter()
        .map(|t| PlaybackSystemSpan {
            page: 1,
            system_index: 0,
            x0: 10.,
            x1: 50.,
            y0: 10.,
            y1: 20.,
            measure_start: t.measure,
            measure_end: t.measure,
            repeat_passes: None,
            start_seconds: t.start_seconds,
            end_seconds: t.end_seconds,
        })
        .collect();
    (times, spans)
}

#[test]
fn jumps_preserve_the_prefix_gap_tail_and_pass_numbers() {
    let source = r"theme = { c'1 | \repeat volta 2 { d'1 | } e'1 | \repeat volta 3 { f'1 | } } \score { \new Staff \theme }";
    let index = build_index(source);
    let layout = build_layout(
        &index,
        &[SvgPage {
            page: 1,
            svg: r#"<svg viewBox="0 0 100 60"/>"#,
        }],
    )
    .unwrap();
    let (times, spans) = grid();
    let order = sequence(&index, &layout, &times, 96, &spans, false, 1536)
        .unwrap()
        .order;
    assert_eq!(
        order.iter().map(|v| v.bar).collect::<Vec<_>>(),
        [0, 1, 1, 2, 3, 3, 3]
    );
    assert_eq!(
        order
            .iter()
            .map(|v| v.passes.first().map(|p| (p.start_measure, p.pass)))
            .collect::<Vec<_>>(),
        [
            None,
            Some((2, 1)),
            Some((2, 2)),
            None,
            Some((4, 1)),
            Some((4, 2)),
            Some((4, 3))
        ]
    );
    assert_eq!(
        tick_runs(&index, &layout, &times, 96, &spans, 1536, false).unwrap(),
        [0..768, 384..1536, 1152..1536, 1152..1536]
    );
}

#[test]
fn ambiguous_measure_spans_cannot_trigger_jumps() {
    let index = build_index(
        r"theme = { \repeat volta 2 { c'1 | d'1 | e'1 | f'1 | } } \score { \new Staff \theme }",
    );
    let layout = build_layout(
        &index,
        &[SvgPage {
            page: 1,
            svg: r#"<svg viewBox="0 0 100 60"/>"#,
        }],
    )
    .unwrap();
    let (times, mut spans) = grid();
    assert!(sequence(&index, &layout, &times, 96, &spans, false, 1536).is_some());
    assert!(sequence(&index, &layout, &times, 96, &spans[..3], false, 1536).is_none());
    spans[1].measure_end = 3;
    assert!(sequence(&index, &layout, &times, 96, &spans, false, 1536).is_none());
}

#[test]
fn exact_jump_preserves_the_meter_on_both_sides_of_a_split() {
    let (times, _) = grid();
    let mut plan = super::super::Plan::default();
    plan.once(0..480);
    plan.once(480..1536);
    plan.order.insert(1, plan.order[0].clone());
    let route = Route::split(plan, &times, 1536).unwrap();
    assert_eq!(route.starts, [0, 384, 480, 768, 1152]);
    assert_eq!(route.measures, [0, 1, 1, 2, 3]);
    assert_eq!(
        route.order.iter().map(|v| v.bar).collect::<Vec<_>>(),
        [0, 1, 0, 1, 2, 3, 4]
    );
}

#[test]
fn exact_jump_rejects_a_boundary_outside_the_midi_track() {
    let (times, _) = grid();
    let mut plan = super::super::Plan::default();
    plan.once(0..1536);
    plan.once(1536..1920);
    assert!(Route::split(plan, &times, 1536).is_none());
}
