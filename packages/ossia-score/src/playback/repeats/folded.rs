use super::{order, sections};
use crate::playback::{MeasureTime, PerformanceTiming, engraved, seconds_at, timing};
use crate::{ScoreIndex, ScoreLayout};
use ossia_types::ScorePlayback;

/// Split only the playback timeline at verified jumps. Each interval keeps
/// its metrical measure even when there is no separate printed column.
struct Route {
    order: Vec<order::Visit>,
    starts: Vec<u64>,
    measures: Vec<usize>,
}

impl Route {
    fn split(plan: super::Plan, times: &[MeasureTime], end: u64) -> Option<Self> {
        let mut starts = times.iter().map(|t| t.start_tick).collect::<Vec<_>>();
        starts.extend(plan.printed.iter().map(|r| r.start));
        starts.sort_unstable();
        starts.dedup();
        if *starts.last()? >= end || times.first()?.start_tick != 0 {
            return None;
        }
        let measures = starts
            .iter()
            .map(|tick| times.partition_point(|t| t.start_tick <= *tick) - 1)
            .collect::<Vec<_>>();
        let order = plan.bar_order(&starts)?;
        Some(Self {
            order,
            starts,
            measures,
        })
    }
}

fn sequence(
    index: &ScoreIndex,
    layout: &ScoreLayout,
    times: &[MeasureTime],
    ppqn: u64,
    systems: &[ossia_types::PlaybackSystemSpan],
    irregular: bool,
    end: u64,
) -> Option<Route> {
    if systems.len() != times.len()
        || systems
            .iter()
            .zip(times)
            .any(|(s, t)| s.measure_start != t.measure || s.measure_end != t.measure)
    {
        return None;
    }
    let starts = times.iter().map(|t| t.start_tick).collect::<Vec<_>>();
    let order = if irregular {
        sections::plan(
            index,
            layout,
            ppqn,
            times.last()?.end_tick,
            order::MidiOrder::Folded,
        )?
        .bar_order(&starts)?
    } else if index.voices.iter().any(|v| !v.music_fragments.is_empty()) {
        sections::segmented(index, layout, times, ppqn)?
    } else {
        let onsets = super::printed_onsets(index, layout, times, ppqn)?;
        let Some(order) = order::parse(index, times.len(), order::MidiOrder::Folded, Some(&onsets))
        else {
            return Route::split(sections::timed(index, layout, ppqn, end)?, times, end);
        };
        order
    };
    Some(Route {
        order,
        starts,
        measures: (0..times.len()).collect(),
    })
}

fn grace_prefix(index: &ScoreIndex, layout: &ScoreLayout, ppqn: u64) -> u64 {
    if timing::lead_in_ticks(index.source(), ppqn) != 0 {
        return 0;
    }
    engraved::midi_origin(index, layout, ppqn)
}

/// Reserve time for the returning grace before each jump to the opening.
/// The initial offset is part of the MIDI clock only once.
fn runs(order: &[order::Visit]) -> impl Iterator<Item = (&[order::Visit], bool)> {
    let mut chunks = order.chunk_by(|a, b| a.bar + 1 == b.bar).peekable();
    std::iter::from_fn(move || {
        let run = chunks.next()?;
        Some((run, chunks.peek().is_some_and(|next| next[0].bar == 0)))
    })
}

/// Use MIDI ticks directly, preserving the original performance tempo map.
pub(in crate::playback) fn tick_runs(
    index: &ScoreIndex,
    layout: &ScoreLayout,
    times: &[MeasureTime],
    ppqn: u64,
    spans: &[ossia_types::PlaybackSystemSpan],
    end_tick: u64,
    irregular: bool,
) -> Option<Vec<std::ops::Range<u64>>> {
    let route = sequence(index, layout, times, ppqn, spans, irregular, end_tick)?;
    let origin = grace_prefix(index, layout, ppqn);
    runs(&route.order)
        .map(|(run, returns)| {
            let first = run[0].bar;
            let end = route
                .starts
                .get(first + run.len())
                .copied()
                .unwrap_or(end_tick);
            let stop = if returns {
                end.checked_sub(origin)?
            } else {
                end
            };
            (stop > route.starts[first]).then_some(route.starts[first]..stop)
        })
        .collect()
}

/// Repeat the finished performance so that ornaments, pedal releases, holds
/// and all simultaneous staves share the same jumps as the playhead.
pub(in crate::playback) fn expand(
    index: &ScoreIndex,
    layout: &ScoreLayout,
    times: &[MeasureTime],
    pages: &[ossia_types::GeometryPage],
    timeline: &PerformanceTiming,
    playback: &mut ScorePlayback,
    midi: &crate::MidiFile,
) {
    let ppqn = timeline.ppqn;
    let irregular = timeline.times.is_empty();
    let clock = &timeline.clock;
    let Some(route) = sequence(
        index,
        layout,
        times,
        ppqn,
        &playback.systems,
        irregular,
        midi.end_tick,
    ) else {
        return;
    };
    // A mid-bar repeat can have its own printed column. Use those columns
    // only when their actual onsets agree with every slice of the route.
    let printed = (route.starts.len() != times.len())
        .then(|| {
            super::practice::printed_bars(
                index,
                layout,
                pages,
                ppqn,
                engraved::midi_origin(index, layout, ppqn),
                false,
            )
        })
        .flatten()
        .filter(|bars| bars.iter().map(|b| b.0).eq(route.starts.iter().copied()));
    let span_at = |bar: usize| match &printed {
        Some(bars) => &bars[bar].1,
        None => &playback.systems[route.measures[bar]],
    };
    let mut systems = Vec::with_capacity(route.order.len());
    let mut notes = Vec::new();
    let mut groups = Vec::new();
    let mut columns = Vec::new();
    let mut beats = Vec::new();
    let mut cursor = 0.;
    let mut tempo = timing::tempo_cursor(ppqn, midi);
    let boundaries = route
        .starts
        .iter()
        .map(|&tick| clock.time(tempo(tick).0))
        .collect::<Vec<_>>();
    let boundary = |bar: usize| {
        boundaries
            .get(bar)
            .copied()
            .unwrap_or(playback.duration_seconds)
    };
    // Keep ties and sustained notes intact within each continuous run. A jump
    // ends any sound still ringing at the right edge.
    let prefix = clock.time(seconds_at(grace_prefix(index, layout, ppqn), ppqn, midi));
    for (run, returns) in runs(&route.order) {
        let start = boundary(run[0].bar);
        let end = boundary(run[0].bar + run.len()) - if returns { prefix } else { 0. };
        if end <= start {
            return;
        }
        let shift = |time: f64| cursor + (time - start);
        for visit in run {
            let mut span = span_at(visit.bar).clone();
            span.start_seconds = shift(boundary(visit.bar));
            span.end_seconds = shift(boundary(visit.bar + 1).min(end));
            span.repeat_passes = (!visit.passes.is_empty()).then(|| visit.passes.clone());
            for pass in span.repeat_passes.iter_mut().flatten() {
                pass.start_measure = span_at(pass.start_measure as usize - 1).measure_start;
            }
            systems.push(span);
        }
        let source = &playback.notes;
        let left = source.partition_point(|n| n.start_seconds < start);
        let right = source.partition_point(|n| n.start_seconds < end);
        for note in &source[left..right] {
            let mut note = note.clone();
            note.duration_seconds = note.duration_seconds.min(end - note.start_seconds);
            note.start_seconds = shift(note.start_seconds);
            notes.push(note);
        }
        let source = &playback.groups;
        let left = source.partition_point(|g| g.start_seconds < Some(start));
        let right = source.partition_point(|g| g.start_seconds < Some(end));
        for group in &source[left..right] {
            let Some(time) = group.start_seconds else {
                continue;
            };
            let mut group = group.clone();
            group.start_seconds = Some(shift(time));
            group.duration_seconds = group.duration_seconds.map(|d| d.min(end - time));
            group.playhead_seconds = group.playhead_seconds.map(|s| shift(s.clamp(start, end)));
            groups.push(group);
        }
        if let Some(source) = &playback.columns {
            let left = source.partition_point(|c| c.start_seconds < start);
            let right = source.partition_point(|c| c.start_seconds < end);
            for column in &source[left..right] {
                let mut column = column.clone();
                column.start_seconds = shift(column.start_seconds);
                columns.push(column);
            }
        }
        if let Some(source) = &playback.beats {
            let left = source.partition_point(|b| b.start_seconds < start);
            let right = source.partition_point(|b| b.start_seconds < end);
            for beat in &source[left..right] {
                let mut beat = beat.clone();
                beat.start_seconds = shift(beat.start_seconds);
                beats.push(beat);
            }
        }
        cursor = shift(end);
    }
    playback.duration_seconds = cursor;
    playback.systems = systems;
    playback.notes = notes;
    playback.groups = groups;
    playback.columns = (!columns.is_empty()).then_some(columns);
    playback.beats = (!beats.is_empty()).then_some(beats);
}

#[cfg(test)]
#[path = "../../../tests/playback/repeats/folded.rs"]
mod tests;
