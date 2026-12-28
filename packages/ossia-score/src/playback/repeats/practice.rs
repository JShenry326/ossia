use super::{engraved, order, seconds_at, MeasureTime, Plan, Visits};
use crate::{MidiFile, ScoreIndex, ScoreLayout};
use ossia_types::{GeometryPage, PlaybackSystemSpan};
use std::collections::HashMap;

/// Anchor barlines to rhythmic objects in the same printed column. A change of
/// clef or key can occupy an empty column without advancing musical time.
pub(super) fn printed_bars(
    index: &ScoreIndex,
    layout: &ScoreLayout,
    pages: &[GeometryPage],
    ppqn: u64,
    origin: u64,
    raw_barlines: bool,
) -> Option<Vec<(u64, PlaybackSystemSpan)>> {
    let mut bars = Vec::new();
    let jianpu = crate::is_jianpu_source(index.source());
    for page in &layout.pages {
        let geometry = pages.iter().find(|p| p.page == page.page)?;
        let systems: HashMap<_, _> = geometry
            .elements
            .iter()
            .filter(|e| {
                matches!(
                    e.region.element_kind.as_deref(),
                    Some("NoteHead" | "TabNoteHead" | "Rest" | "MultiMeasureRest")
                )
            })
            .flat_map(|e| e.graphic_ids.iter().map(move |id| (id, e.system_index)))
            .collect();
        let events = page
            .objects
            .iter()
            .filter_map(|object| {
                if object.hit_only || object.note.as_ref().is_some_and(|n| n.grace_numerator != 0) {
                    return None;
                }
                let system = (*systems.get(object.graphic_id.as_ref()?)?)?;
                let time = object.timing?;
                let tick = engraved::moment_ticks(time.numerator.into(), time.denominator, ppqn)?
                    .checked_add(origin)?;
                Some((system, object.bbox.center().0, tick))
            })
            .collect::<Vec<_>>();
        let padding = if jianpu { 0. } else { 1.2 * page.staff_space };
        // Layout may have joined adjacent columns assigned the same source
        // number. Recover the original boundaries before testing the meter.
        let columns: Vec<_> = if raw_barlines {
            page.systems
                .iter()
                .enumerate()
                .flat_map(|(i, system)| system.bar_xs.windows(2).map(move |xs| (i, xs[0], xs[1])))
                .collect()
        } else {
            layout
                .columns
                .iter()
                .filter(|c| c.page == page.page)
                .map(|c| (c.system_index, c.x0, c.x1))
                .collect()
        };
        for (system_index, x0, x1) in columns {
            let Some(&(_, x, tick)) = events
                .iter()
                .filter(|(system, x, _)| *system == system_index && *x >= x0 && *x < x1)
                .min_by(|a, b| a.2.cmp(&b.2).then_with(|| a.1.total_cmp(&b.1)))
            else {
                continue;
            };
            if bars.last().is_some_and(|(prev, _)| *prev >= tick) {
                return None;
            }
            let system = page.systems.get(system_index)?;
            let measure = u32::try_from(bars.len() + 1).ok()?;
            bars.push((
                tick,
                PlaybackSystemSpan {
                    page: page.page,
                    system_index,
                    measure_start: measure,
                    measure_end: measure,
                    repeat_passes: None,
                    start_seconds: 0.,
                    end_seconds: 0.,
                    x0: x,
                    x1,
                    y0: system.top - padding,
                    y1: system.bot + padding,
                },
            ));
        }
    }
    if bars.first()?.0 != origin {
        return None;
    }
    bars[0].0 = 0;
    Some(bars)
}

/// Explicit mid-bar lines can coexist with automatic meter barlines.
/// Merge only when the printed events confirm every downbeat and the
/// resulting measure count agrees with the indexed score.
pub(in crate::playback) fn metered_grid(
    index: &ScoreIndex,
    layout: &ScoreLayout,
    pages: &[GeometryPage],
    midi: &MidiFile,
    ppqn: u64,
    times: &[MeasureTime],
) -> Option<Vec<PlaybackSystemSpan>> {
    let origin = engraved::midi_origin(index, layout, ppqn);
    if !engraved::follows_printed_time(layout, midi, ppqn, origin) {
        return None;
    }
    let bars = printed_bars(index, layout, pages, ppqn, origin, true)?;
    merge_columns(bars, times)
}

fn merge_columns(
    bars: Vec<(u64, PlaybackSystemSpan)>,
    times: &[MeasureTime],
) -> Option<Vec<PlaybackSystemSpan>> {
    let mut spans: Vec<PlaybackSystemSpan> = Vec::new();
    let mut previous = None;
    for (tick, mut span) in bars {
        if previous.replace(tick).is_some_and(|prev| prev >= tick) {
            return None;
        }
        let bar = times.partition_point(|t| t.end_tick <= tick);
        let time = times.get(bar)?;
        if tick == time.start_tick && bar == spans.len() {
            span.measure_start = time.measure;
            span.measure_end = time.measure;
            span.start_seconds = time.start_seconds;
            span.end_seconds = time.end_seconds;
            spans.push(span);
        } else {
            let last = spans.last_mut()?;
            if last.measure_start != time.measure {
                return None;
            }
            // Keep the downbeat's page coordinates across a system break.
            // Individual attacks carry their own graphic positions.
            if last.page == span.page && last.system_index == span.system_index {
                last.x1 = span.x1;
            }
        }
    }
    (!spans.is_empty() && spans.len() == times.len()).then_some(spans)
}

impl Plan {
    /// Lift section visits to printed bars. Reject any jump inside a bar.
    pub(super) fn bar_order(&self, starts: &[u64]) -> Option<Vec<order::Visit>> {
        let mut boundaries = self
            .printed
            .iter()
            .map(|section| starts.binary_search(&section.start).ok())
            .collect::<Option<Vec<_>>>()?;
        boundaries.push(starts.len());
        let mut result = Vec::new();
        for visit in &self.order {
            let mut passes = visit.passes.clone();
            for pass in &mut passes {
                let first = *boundaries.get(pass.start_measure.checked_sub(1)? as usize)?;
                pass.start_measure = u32::try_from(first + 1).ok()?;
            }
            let bars = boundaries[visit.bar]..boundaries[visit.bar + 1];
            if result.len().checked_add(bars.len())? > 65_536 {
                return None;
            }
            result.extend(bars.map(|bar| order::Visit {
                bar,
                passes: passes.clone(),
            }));
        }
        Some(result)
    }
}

/// Project printed bars through verified repeat visits, including separate endings.
/// Never split a loop at an unverified mid-bar jump.
pub(in crate::playback) fn practice_grid(
    index: &ScoreIndex,
    layout: &ScoreLayout,
    pages: &[GeometryPage],
    midi: &MidiFile,
    ppqn: u64,
    visits: Option<&Visits>,
) -> Option<(Vec<PlaybackSystemSpan>, Vec<MeasureTime>)> {
    let origin = engraved::midi_origin(index, layout, ppqn);
    if visits.is_none()
        && index.source().contains(r"\repeat")
        && !engraved::follows_printed_time(layout, midi, ppqn, origin)
    {
        return None;
    }
    let bars = printed_bars(index, layout, pages, ppqn, origin, false)?;
    let performed = if let Some(visits) = visits {
        let starts = bars.iter().map(|b| b.0).collect::<Vec<_>>();
        let order = visits.plan.bar_order(&starts)?;
        let mut result = Vec::with_capacity(order.len());
        let mut tick = 0u64;
        for visit in order {
            let (start, span) = &bars[visit.bar];
            let end = starts
                .get(visit.bar + 1)
                .copied()
                .unwrap_or(visits.midi.end_tick);
            let mut span = span.clone();
            span.repeat_passes = (!visit.passes.is_empty()).then_some(visit.passes);
            result.push((tick, span));
            tick = tick.checked_add(end.checked_sub(*start)?)?;
        }
        result
    } else {
        bars
    };
    let mut spans = Vec::new();
    let mut times = Vec::new();
    for (i, (start, span)) in performed.iter().enumerate() {
        let end = performed.get(i + 1).map_or(midi.end_tick, |b| b.0);
        if end <= *start {
            return None;
        }
        let mut span = span.clone();
        span.start_seconds = seconds_at(*start, ppqn, midi);
        span.end_seconds = seconds_at(end, ppqn, midi);
        // An invisible barline can change the meter inside one selectable column.
        let mut tick = *start;
        while tick < end {
            let next = midi.time_signatures.partition_point(|s| s.tick <= tick);
            let signature = next.checked_sub(1)?;
            let stop = midi
                .time_signatures
                .get(next)
                .map_or(end, |s| end.min(s.tick));
            times.push(MeasureTime {
                start_tick: tick,
                end_tick: stop,
                signature,
                measure: span.measure_start,
                start_seconds: seconds_at(tick, ppqn, midi),
                end_seconds: seconds_at(stop, ppqn, midi),
            });
            tick = stop;
        }
        spans.push(span);
    }
    Some((spans, times))
}

#[cfg(test)]
#[path = "../../../tests/playback/repeats/practice.rs"]
mod tests;
