use super::{Plan, engraved, order};
use crate::{ScoreIndex, ScoreLayout, index::Syntax};
use std::{collections::BTreeMap, ops::Range};

/// Resolve explicit repeat bodies and endings independently of measure numbers.
pub(super) fn plan(
    index: &ScoreIndex,
    layout: &ScoreLayout,
    ppqn: u64,
    end: u64,
    mode: order::MidiOrder,
) -> Option<Plan> {
    let events = engraved_events(index, layout, ppqn)?;
    from_events(&Syntax::new(index.source()), &events, end, mode, None)
}

type Events = BTreeMap<usize, Range<u64>>;

fn engraved_events(index: &ScoreIndex, layout: &ScoreLayout, ppqn: u64) -> Option<Events> {
    let origin = engraved::midi_origin(index, layout, ppqn);
    let mut events = BTreeMap::new();
    for object in layout.pages.iter().flat_map(|page| &page.objects) {
        if object.hit_only
            || !matches!(
                object.kind.as_str(),
                "NoteHead" | "TabNoteHead" | "Rest" | "MultiMeasureRest"
            )
            || object
                .note
                .as_ref()
                .is_some_and(|note| note.grace_numerator != 0)
        {
            continue;
        }
        let (Some(span), Some(time)) = (&object.span, object.timing) else {
            continue;
        };
        let Some(start) = engraved::moment_ticks(time.numerator.into(), time.denominator, ppqn)
            .and_then(|tick| tick.checked_add(origin))
        else {
            continue;
        };
        let Some(len) = engraved::moment_ticks(
            time.duration_numerator.into(),
            time.duration_denominator,
            ppqn,
        ) else {
            continue;
        };
        let ticks = start..start.checked_add(len)?;
        if events
            .insert(span.byte_start, ticks.clone())
            .is_some_and(|old| old != ticks)
        {
            return None;
        }
    }
    Some(events)
}

/// A converted staff wraps its numbered voice fragments in staff-level
/// repeats. Map those declarations to the meter, retaining engraved ticks
/// separately so each jump must also have a matching performed boundary.
pub(super) fn segmented(
    index: &ScoreIndex,
    layout: &ScoreLayout,
    times: &[super::MeasureTime],
    ppqn: u64,
) -> Option<Vec<order::Visit>> {
    if index.max_measures as usize != times.len() {
        return None;
    }
    let mut events = engraved_events(index, layout, ppqn)?;
    let mut bars = Events::new();
    let origin = engraved::midi_origin(index, layout, ppqn);
    for voice in index
        .voices
        .iter()
        .filter(|v| !v.music_fragments.is_empty())
    {
        for measure in &voice.measures {
            let time = times.get(measure.measure_start.checked_sub(1)? as usize)?;
            bars.insert(measure.span.byte_start, time.start_tick..time.end_tick);
        }
    }
    // The opening grace belongs to the first bar, before its main attack.
    if origin > 0 {
        for range in events.values_mut().filter(|r| r.start == origin) {
            range.start = 0;
        }
    }
    let plan = from_events(
        &Syntax::new(index.source()),
        &events,
        times.last()?.end_tick,
        order::MidiOrder::Folded,
        Some(&bars),
    )?;
    plan.bar_order(&times.iter().map(|t| t.start_tick).collect::<Vec<_>>())
}

/// Recover exact jumps when a section ends inside a bar or a silent
/// timing voice spans several bars. Require a complete printed clock.
pub(super) fn timed(index: &ScoreIndex, layout: &ScoreLayout, ppqn: u64, end: u64) -> Option<Plan> {
    let mut events = engraved_events(index, layout, ppqn)?;
    let syntax = Syntax::new(index.source());
    for voice in &index.voices {
        let span = &voice.music_span;
        let tokens = &syntax.tokens;
        let first = tokens.partition_point(|t| t.byte_start < span.byte_start);
        let last = tokens.partition_point(|t| t.byte_start < span.byte_end);
        let tokens = &tokens[first..last];
        if !tokens.iter().any(|t| t.command() == Some("repeat")) {
            continue;
        }
        if tokens.iter().any(is_spacer) {
            add_spacers(&mut events, tokens, ppqn, end)?;
        }
    }
    if events.values().map(|r| r.end).max()? != end {
        return None;
    }
    from_events(&syntax, &events, end, order::MidiOrder::Folded, None)
}

fn is_spacer(token: &crate::Token) -> bool {
    token.kind == crate::TokenKind::Skip || token.command() == Some("skip")
}

/// Invisible spacers can extend either edge of a repeat. Use the full
/// written rhythm only if its visible events agree with the engraving.
fn add_spacers(events: &mut Events, tokens: &[crate::Token], ppqn: u64, end: u64) -> Option<()> {
    let mut tick = 0u64;
    let mut tokens_left = tokens.iter();
    for (from, to, n, d) in crate::index::printed_durations(tokens)? {
        let start = tick;
        tick = tick.checked_add(engraved::moment_ticks(n.into(), d, ppqn)?)?;
        if tick <= start || tick > end {
            return None;
        }
        let token = tokens_left.find(|t| t.byte_start == from)?;
        if is_spacer(token) {
            events.insert(from, start..tick);
        } else if bounds(events, from..to)? != (start..tick) {
            return None;
        }
    }
    (tick == end).then_some(())
}

fn bounds(events: &Events, bytes: Range<usize>) -> Option<Range<u64>> {
    let mut ticks = events.range(bytes).map(|(_, range)| range);
    let mut result = ticks.next()?.clone();
    for tick in ticks {
        result.start = result.start.min(tick.start);
        result.end = result.end.max(tick.end);
    }
    Some(result)
}

fn from_events(
    syntax: &Syntax,
    events: &Events,
    end: u64,
    mode: order::MidiOrder,
    bars: Option<&Events>,
) -> Option<Plan> {
    if syntax.malformed {
        return None;
    }
    // Unreferenced definitions have no engraved occurrences. Do not
    // discard a real jump just because another definition contains one.
    let references = syntax
        .tokens
        .iter()
        .filter_map(|t| t.command())
        .collect::<std::collections::HashSet<_>>();
    let mut unused = syntax
        .assignments()
        .into_iter()
        .filter(|a| !references.contains(a.name.as_str()))
        .peekable();
    let mut repeats = BTreeMap::<u64, (Repeat, bool)>::new();
    for (i, token) in syntax.tokens.iter().enumerate() {
        if token.command() != Some("repeat") {
            continue;
        }
        while unused.peek().is_some_and(|a| a.end <= i) {
            unused.next();
        }
        if unused.peek().is_some_and(|a| a.rhs <= i)
            || syntax.tokens.get(i + 1)?.raw.trim_matches('"') == "tremolo"
        {
            continue;
        }
        let (sections, order) = order::sections(syntax, i)?;
        let mut ranges = Vec::new();
        let mut aligned = true;
        for bytes in sections {
            let actual = bounds(events, bytes.clone())?;
            // Ordinary staves have no fragment numbers. Keep their actual
            // times, which bar_order also checks against the MIDI downbeats.
            let written = bars.and_then(|map| bounds(map, bytes));
            aligned &= written.as_ref().is_none_or(|range| *range == actual);
            ranges.push(written.unwrap_or(actual));
        }
        let start = ranges.first()?.start;
        let entry = (ranges, order);
        if let Some((previous, confirmed)) = repeats.get_mut(&start) {
            if previous == &entry {
                *confirmed |= aligned;
                continue;
            }
            if bars.is_none() && shares_first_pass(&entry, previous) {
                continue;
            }
            if bars.is_some() || !shares_first_pass(previous, &entry) {
                return None;
            }
        }
        repeats.insert(start, (entry, aligned));
    }
    if repeats.is_empty() {
        return None;
    }
    let mut plan = Plan::default();
    let mut cursor = 0;
    for (start, ((ranges, order), confirmed)) in repeats {
        // A staff with no matching declaration cannot validate this jump.
        if !confirmed {
            return None;
        }
        if start > cursor {
            plan.once(cursor..start);
            cursor = start;
        }
        let base = plan.printed.len();
        for range in ranges {
            if range.start != cursor || range.end <= range.start {
                return None;
            }
            cursor = range.end;
            plan.printed.push(range);
        }
        for mut visit in order {
            visit.bar += base;
            for pass in &mut visit.passes {
                pass.start_measure = pass.start_measure.checked_add(u32::try_from(base).ok()?)?;
            }
            plan.order.push(visit);
        }
        if plan.order.len() > 65_536 {
            return None;
        }
    }
    let performed = plan.order.iter().try_fold(0u64, |sum, visit| {
        let range = &plan.printed[visit.bar];
        sum.checked_add(range.end - range.start)
    })?;
    let tail = end.checked_sub(match mode {
        order::MidiOrder::Folded => cursor,
        order::MidiOrder::Unfolded => performed,
    })?;
    let printed_end = cursor.checked_add(tail)?;
    // Matching attacks may simply be two consecutive identical written phrases.
    if events.values().any(|event| event.end > printed_end) {
        return None;
    }
    if tail > 0 {
        plan.once(cursor..printed_end);
    }
    Some(plan)
}

type Repeat = (Vec<Range<u64>>, Vec<order::Visit>);

/// MusicXML may put ending brackets on only one staff. A plain repeat
/// on another staff must span exactly the body and the first ending.
fn shares_first_pass(plain: &Repeat, bracketed: &Repeat) -> bool {
    let ([whole], [body, first, second]) = (plain.0.as_slice(), bracketed.0.as_slice()) else {
        return false;
    };
    plain.1.len() == 2
        && bracketed.1.iter().map(|visit| visit.bar).eq([0, 1, 0, 2])
        && whole.start == body.start
        && body.end == first.start
        && whole.end == first.end
        && first.end == second.start
}

#[cfg(test)]
#[path = "../../../tests/playback/repeats/sections.rs"]
mod tests;
