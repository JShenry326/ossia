use super::{MeasureTime, MidiCluster, unsupported};
use crate::{MidiDivision, MidiFile, measure_ticks};
use ossia_types::AppError;
use std::collections::BTreeMap;

/// Playback delay encoded by the silent grace skip in Ossia's tempo voice.
pub fn playback_lead_in_ms(source: &str) -> u32 {
    if !source.contains("Devnull") || !source.contains(r"\grace") {
        return 0;
    }
    let tokens = crate::tokenize(source);
    let words: Vec<_> = tokens
        .iter()
        .filter(|t| !t.trivia())
        .map(|t| t.raw.as_str())
        .collect();
    words
        .windows(9)
        .find_map(|w| {
            let [
                r"\new",
                "Devnull",
                "{",
                r"\grace",
                "{",
                "s4",
                "*",
                ratio,
                "}",
            ] = w
            else {
                return None;
            };
            ratio.strip_suffix("/225")?.parse::<u32>().ok()
        })
        .unwrap_or(0)
}

pub(super) fn lead_in_ticks(source: &str, ppqn: u64) -> u64 {
    u64::from(playback_lead_in_ms(source))
        .checked_mul(ppqn)
        .unwrap_or(0)
        / 1000
}

pub(super) fn first_measure(
    source: &str,
    midi: &MidiFile,
    ppqn: u64,
    lead_in: u64,
) -> Option<crate::FirstMeasure> {
    let pickup = pickup_ticks(source, ppqn);
    if lead_in == 0 && pickup.is_none() {
        return None;
    }
    // LilyPond can emit default 4/4 during silent grace time and the
    // written signature at the first downbeat.
    let signature_index = midi
        .time_signatures
        .partition_point(|s| s.tick <= lead_in)
        .checked_sub(1)?;
    let written = pickup.unwrap_or(measure_ticks(ppqn, &midi.time_signatures[signature_index])?);
    Some(crate::FirstMeasure {
        length: written.checked_add(lead_in)?,
        signature_index,
        lead_in,
    })
}

fn pickup_ticks(source: &str, ppqn: u64) -> Option<u64> {
    if !source.contains(r"\partial") {
        return None;
    }
    let syntax = crate::index::Syntax::new(source);
    if syntax.malformed {
        return None;
    }
    let mut definitions = BTreeMap::new();
    let mut last = None;
    for assignment in syntax.assignments() {
        let opening = opening(
            &syntax,
            assignment.rhs..assignment.end,
            &definitions,
            ppqn,
            0,
        );
        last = Some((assignment.end, opening));
        definitions.insert(assignment.name, opening);
    }
    let end = syntax.tokens.len();
    let start = syntax
        .tokens
        .iter()
        .enumerate()
        .find(|(i, t)| syntax.depth[*i] == 0 && t.command() == Some("score"))
        .map(|(i, _)| i)
        .or_else(|| last.map(|(end, _)| end))
        .unwrap_or(0);
    if start == end {
        return last?.1?.pickup;
    }
    opening(&syntax, start..end, &definitions, ppqn, 0)?.pickup
}

/// The main clock advances on notes, rests and skips, but not on grace
/// expressions. Cache this prefix per definition to avoid expanding references.
#[derive(Clone, Copy, Default)]
struct Opening {
    pickup: Option<u64>,
    advanced: bool,
}

impl Opening {
    fn merge(&mut self, other: Self) -> Option<()> {
        if let Some(ticks) = other.pickup {
            if self.pickup.replace(ticks).is_some_and(|old| old != ticks) {
                return None;
            }
        }
        self.advanced |= other.advanced;
        Some(())
    }
}

fn opening(
    syntax: &crate::index::Syntax,
    range: std::ops::Range<usize>,
    definitions: &BTreeMap<String, Option<Opening>>,
    ppqn: u64,
    depth: usize,
) -> Option<Opening> {
    use crate::TokenKind;
    if depth > 64 {
        return None;
    }
    let tokens = &syntax.tokens;
    let mut result = Opening::default();
    let mut i = range.start;
    while i < range.end && !result.advanced {
        let t = &tokens[i];
        if t.mode == crate::Mode::Text {
            i += 1;
            continue;
        }
        if t.raw == "<<" {
            for (start, end) in
                syntax.branches_with_references(i, |name| definitions.contains_key(name))?
            {
                result.merge(opening(syntax, start..end, definitions, ppqn, depth + 1)?)?;
            }
            i = syntax.close[i]? + 1;
            continue;
        }
        match t.command() {
            Some("partial") => result.merge(Opening {
                pickup: Some(partial_duration(&tokens[i + 1..range.end], ppqn)?),
                advanced: false,
            })?,
            Some("grace" | "acciaccatura" | "appoggiatura" | "slashedGrace" | "slashed-grace") => {
                let arg = tokens.get(i + 1)?;
                i = if arg.kind == TokenKind::ChordO {
                    i + 2
                        + tokens[i + 1..range.end]
                            .iter()
                            .position(|t| t.kind == TokenKind::ChordC)?
                } else if arg.kind == TokenKind::Note
                    || arg.kind == TokenKind::Rest
                    || arg.kind == TokenKind::Skip
                {
                    i + 2
                } else {
                    syntax.expression(i + 1, range.end)?.1
                };
                continue;
            }
            Some("layout" | "midi" | "header" | "paper" | "with")
                if tokens.get(i + 1).is_some_and(|t| t.raw == "{") =>
            {
                i = syntax.close[i + 1]?
            }
            Some("relative" | "fixed" | "key" | "transposition")
                if tokens.get(i + 1).is_some_and(|t| t.kind == TokenKind::Note) =>
            {
                i += 1
            }
            Some("transpose") => i += 2,
            Some("skip") => result.advanced = true,
            Some(name) => {
                if let Some(value) = definitions.get(name) {
                    result.merge((*value)?)?;
                }
            }
            None if matches!(
                t.kind,
                TokenKind::Note | TokenKind::Rest | TokenKind::Drum | TokenKind::Skip
            ) =>
            {
                result.advanced = true
            }
            _ => {}
        }
        i += 1;
    }
    Some(result)
}

fn partial_duration(tokens: &[crate::Token], ppqn: u64) -> Option<u64> {
    let mut args = tokens.iter();
    let raw = &args.next()?.raw;
    let digits = raw.trim_end_matches('.');
    let denominator: u64 = digits.parse().ok()?;
    let dots = u32::try_from(raw.len().checked_sub(digits.len())?).ok()?;
    let factor = 1u64.checked_shl(dots)?;
    let mut numerator = ppqn
        .checked_mul(4)?
        .checked_mul(factor.checked_mul(2)?.checked_sub(1)?)?;
    let mut denominator = denominator.checked_mul(factor)?;
    // MusicXML pickups use scaled durations such as \partial 32*12.
    if args.next().is_some_and(|t| t.raw == "*") {
        let scale = args.next()?.raw.as_str();
        let (n, d) = scale.split_once('/').unwrap_or((scale, "1"));
        numerator = numerator.checked_mul(n.trim().parse().ok()?)?;
        denominator = denominator.checked_mul(d.trim().parse().ok()?)?;
    }
    if numerator == 0 || denominator == 0 || numerator % denominator != 0 {
        return None;
    }
    Some(numerator / denominator)
}

pub(super) fn ppqn(midi: &MidiFile) -> Result<u64, AppError> {
    match midi.division {
        MidiDivision::Ppqn { ticks_per_quarter } if midi.format != 2 && ticks_per_quarter > 0 => {
            Ok(u64::from(ticks_per_quarter))
        }
        _ => Err(unsupported("playback requires a shared PPQN MIDI timeline")),
    }
}

pub(super) fn seconds_at(tick: u64, ppqn: u64, midi: &MidiFile) -> f64 {
    tempo_cursor(ppqn, midi)(tick).0
}

/// Return elapsed seconds and active tempo for successive nondecreasing ticks.
pub(super) fn tempo_cursor(ppqn: u64, midi: &MidiFile) -> impl FnMut(u64) -> (f64, u32) + '_ {
    let mut cursor = 0u64;
    let mut seconds = 0.0;
    let mut tempo = 500_000u32;
    let mut changes = midi.tempos.iter().peekable();
    let duration =
        move |ticks: u64, tempo: u32| ticks as f64 * f64::from(tempo) / (ppqn as f64 * 1_000_000.0);
    move |tick| {
        while let Some(change) = changes.next_if(|change| change.tick <= tick) {
            seconds += duration(change.tick - cursor, tempo);
            cursor = change.tick;
            tempo = change.microseconds_per_quarter;
        }
        (seconds + duration(tick - cursor, tempo), tempo)
    }
}

pub(super) fn measure_times(
    midi: &MidiFile,
    ppqn: u64,
    last_tick: u64,
    pickup: Option<crate::FirstMeasure>,
) -> Option<Vec<MeasureTime>> {
    let signatures = &midi.time_signatures;
    if signatures
        .first()
        .is_none_or(|signature| signature.tick != 0)
    {
        return None;
    }
    let mut result = Vec::new();
    let mut signature_index = pickup.map_or(0, |m| m.signature_index);
    let mut tick = 0u64;
    let mut measure = 1u32;
    while tick < last_tick {
        if let Some(next) = signatures.get(signature_index + 1) {
            if next.tick < tick {
                return None;
            }
            if next.tick == tick {
                signature_index += 1;
            }
        }
        let active_signature = signature_index;
        let signature = signatures.get(signature_index)?;
        let length = if measure == 1 {
            pickup.map_or(measure_ticks(ppqn, signature)?, |m| m.length)
        } else {
            measure_ticks(ppqn, signature)?
        };
        let end = tick.checked_add(length)?;
        if let Some(next) = signatures
            .get(signature_index + 1)
            .filter(|next| next.tick < end)
        {
            // LilyPond may emit a meter change at a grace note before the barline
            // and repeat the same signature at the actual barline.
            let boundary = signatures.get(signature_index + 2)?;
            if boundary.tick != end
                || boundary.numerator != next.numerator
                || boundary.denominator != next.denominator
            {
                return None;
            }
            signature_index += 1;
        }
        result.push(MeasureTime {
            start_tick: tick,
            end_tick: end,
            signature: active_signature,
            measure,
            start_seconds: seconds_at(tick, ppqn, midi),
            end_seconds: seconds_at(end, ppqn, midi),
        });
        measure = measure.checked_add(1)?;
        tick = end;
    }
    Some(result)
}

pub(super) fn beats(
    times: &[MeasureTime],
    midi: &MidiFile,
    ppqn: u64,
    pickup: Option<crate::FirstMeasure>,
    clock: &super::Clock,
) -> Vec<ossia_types::PlaybackBeat> {
    let mut beats = Vec::new();
    let mut time_at = tempo_cursor(ppqn, midi);
    let lead = pickup.map_or(0, |first| first.lead_in);
    for bar in times {
        let meter = &midi.time_signatures[bar.signature];
        let dotted =
            meter.denominator == 8 && meter.numerator >= 6 && meter.numerator.is_multiple_of(3);
        let count = meter.numerator / if dotted { 3 } else { 1 };
        let Some(length) = measure_ticks(ppqn, meter) else {
            return Vec::new();
        };
        if count == 0 || length % u64::from(count) != 0 {
            return Vec::new();
        }
        let step = length / u64::from(count);
        // Count back from the barline so even a fractional pickup keeps its phase.
        for index in 0..count {
            let Some(tick) = bar.end_tick.checked_sub(step * u64::from(count - index)) else {
                continue;
            };
            if tick < bar.start_tick.max(lead) {
                continue;
            }
            let (seconds, tempo) = time_at(tick);
            beats.push(ossia_types::PlaybackBeat {
                start_seconds: clock.time(seconds),
                bpm: 60_000_000. / clock.stretch(seconds) * ppqn as f64
                    / (f64::from(tempo) * step as f64),
                index,
                count,
                denominator: if dotted { 4 } else { meter.denominator },
                dotted,
            });
        }
    }
    beats
}

#[cfg(test)]
#[path = "../../tests/playback/timing.rs"]
mod tests;

pub(super) fn midi_clusters(
    midi: &MidiFile,
    ppqn: u64,
    pickup: Option<crate::FirstMeasure>,
) -> Result<Vec<MidiCluster>, AppError> {
    let mut grouped = BTreeMap::<(u64, u64, usize, u8), Vec<u8>>::new();
    for track in &midi.tracks {
        for note in &track.notes {
            let duration = note
                .playback_duration()
                .ok_or_else(|| unsupported("playback requires note-off timing"))?;
            grouped
                .entry((note.time, duration, track.track, note.channel))
                .or_default()
                .push(note.note);
        }
    }
    let last_tick = midi
        .tracks
        .iter()
        .flat_map(|track| &track.notes)
        .map(|note| {
            note.time
                .saturating_add(note.playback_duration().unwrap_or(0))
        })
        .max()
        .unwrap_or(0);
    let measures = measure_times(midi, ppqn, last_tick, pickup);
    Ok(grouped
        .into_iter()
        .map(
            |((start_tick, duration_tick, track, channel), mut pitches)| {
                pitches.sort_unstable();
                pitches.dedup();
                MidiCluster {
                    start_tick,
                    duration_tick,
                    pitches,
                    measure: measures.as_ref().and_then(|times| {
                        let start = seconds_at(start_tick, ppqn, midi);
                        times
                            .iter()
                            .find(|time| start >= time.start_seconds && start < time.end_seconds)
                            .map(|time| time.measure)
                    }),
                    track,
                    channel,
                }
            },
        )
        .collect())
}
