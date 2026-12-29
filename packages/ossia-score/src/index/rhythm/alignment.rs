use super::{MeterFraction, Scan, scan_rhythm};
use crate::index::{Measure, ScoreIndex, StaffVoices, Syntax};
use crate::{SourceSpan, Token};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt;

/// Written durations for all comparable staves at one timing discrepancy.
/// Values are exact counts of 1/unit notes. Fractions retain their denominators.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffMismatch {
    pub start: u32,
    pub end: u32,
    pub repeat_end: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat_start: Option<u32>,
    pub difference: String,
    pub span: SourceSpan,
    unit: u64,
    totals: bool,
    staves: Vec<StaffDuration>,
    #[serde(skip)]
    origins: Vec<(Boundary, usize, MeterFraction)>,
}

#[derive(Debug, Serialize)]
struct StaffDuration {
    staff: String,
    value: String,
}

impl StaffMismatch {
    /// Match the event kind, source command and exact whole-note position.
    pub fn matches_repeat(&self, opening: bool, byte: usize, tick: i64, scale: i64) -> bool {
        scale > 0
            && tick >= 0
            && self.origins.iter().any(|(kind, origin, time)| {
                (*kind == Boundary::Start) == opening
                    && *origin == byte
                    && u128::from(time.numerator) * scale as u128
                        == u128::from(time.denominator) * tick as u128
            })
    }
}

impl fmt::Display for StaffMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.start == self.end {
            write!(f, "measure {}", self.start)?;
        } else {
            write!(f, "measures {}–{}", self.start, self.end)?;
        }
        let unit = match self.unit {
            8 => "eighth",
            16 => "sixteenth",
            _ => "quarter",
        };
        let duration = |value: &str| {
            if let Some((n, d)) = value.split_once('/') {
                if matches!((n.parse::<u128>(), d.parse::<u128>()), (Ok(n),Ok(d)) if n<d) {
                    let article = if self.unit == 8 { "an" } else { "a" };
                    return format!("{value} of {article} {unit} note");
                }
            }
            format!("{value} {unit} note{}", if value == "1" { "" } else { "s" })
        };
        for (i, row) in self.staves.iter().enumerate() {
            write!(
                f,
                "{}staff {} has {} {}",
                if i == 0 { ": " } else { ", " },
                row.staff,
                duration(&row.value),
                if self.totals {
                    "in total"
                } else {
                    "per measure"
                }
            )?;
        }
        let difference = duration(&self.difference);
        if let Some(start) = self.repeat_start {
            write!(
                f,
                ". The repeat starts at measure {start} with a difference of {difference}."
            )?;
        } else if let Some(end) = self.repeat_end {
            write!(
                f,
                ". The repeat ends at measure {end} with a difference of {difference}."
            )?;
        } else {
            write!(f, ". The staves finish {difference} apart.")?;
        }
        write!(f, " Check rests, durations and time signatures.")
    }
}

impl MeterFraction {
    fn in_units(self, unit: u64) -> String {
        let n = u128::from(self.numerator) * u128::from(unit);
        let d = u128::from(self.denominator);
        let divisor = super::gcd((n % d) as u64, self.denominator) as u128;
        if d == divisor {
            (n / d).to_string()
        } else {
            format!("{}/{}", n / divisor, d / divisor)
        }
    }

    fn distance(self, other: Self) -> Option<Self> {
        let n = (u128::from(self.numerator) * u128::from(other.denominator))
            .abs_diff(u128::from(other.numerator) * u128::from(self.denominator));
        Self::new(
            n.try_into().ok()?,
            self.denominator.checked_mul(other.denominator)?,
        )
    }
}

struct Bar<'a> {
    measure: &'a Measure,
    length: MeterFraction,
    elapsed: MeterFraction,
    repeat_end: Option<usize>,
    next_repeat: Option<usize>,
}

struct Timeline<'a> {
    staff: &'a StaffVoices,
    bars: Vec<Bar<'a>>,
}

fn label(staff: &StaffVoices) -> String {
    let number = staff.staff_index + 1;
    match staff.instrument_name.as_ref().or(staff.label.as_ref()) {
        Some(name) => format!("{number} ({name})"),
        None => number.to_string(),
    }
}

fn timeline<'a>(
    index: &'a ScoreIndex,
    staff: &'a StaffVoices,
    tokens: &[Token],
    ends: &[(usize, usize)],
    starts: &[usize],
) -> Option<Timeline<'a>> {
    let [name] = staff.voices.as_slice() else {
        return None;
    };
    let voice = index.voice(name)?;
    if voice.measure_groups.len() > 1 {
        return None;
    }
    let mut atoms = Vec::new();
    for span in voice.music_spans() {
        let from = tokens.partition_point(|t| t.byte_start < span.byte_start);
        let to = tokens.partition_point(|t| t.byte_start < span.byte_end);
        let input = &tokens[from..to];
        if input.iter().any(|t| matches!(t.raw.as_str(), "<<" | ">>")) {
            return None;
        }
        let scan = scan_rhythm(input, Scan::EventDurations)?;
        if !voice.music_fragments.is_empty() && !scan.atoms.first()?.explicit {
            return None;
        }
        atoms.extend(scan.atoms);
    }
    let mut atoms = atoms.into_iter().peekable();
    let mut bars = vec![];
    let mut elapsed = MeterFraction::new(0, 1)?;
    for (i, m) in voice.measures.iter().enumerate() {
        if m.measure_start != i as u32 + 1
            || m.measure_start != m.measure_end
            || atoms.peek()?.byte_start < m.span.byte_start
        {
            return None;
        }
        let mut length = MeterFraction::new(0, 1)?;
        let mut last = None;
        while let Some(atom) = atoms.next_if(|a| a.byte_start < m.span.byte_end) {
            length = length.add(atom.duration)?;
            last = Some(atom.byte_end);
        }
        let last = last?;
        let until = atoms.peek().map_or(voice.span.byte_end, |a| a.byte_start);
        let repeat_end = ends
            .get(ends.partition_point(|e| e.0 < last))
            .filter(|e| e.0 < until)
            .map(|e| e.1);
        let next_repeat = starts
            .get(starts.partition_point(|&p| p < last))
            .copied()
            .filter(|&p| atoms.peek().is_some() && p < until);
        elapsed = elapsed.add(length)?;
        bars.push(Bar {
            measure: m,
            length,
            elapsed,
            repeat_end,
            next_repeat,
        });
    }
    if atoms.next().is_some() || bars.is_empty() {
        return None;
    }
    Some(Timeline { staff, bars })
}

// Only declarations directly enclosed by simultaneous music share an origin.
// A sequential group inside it may include a lead-in, so it starts a new scope.
fn parallel_groups(syntax: &Syntax) -> Vec<Option<usize>> {
    let mut groups = Vec::with_capacity(syntax.tokens.len());
    let mut stack = Vec::new();
    let mut group = None;
    for (i, t) in syntax.tokens.iter().enumerate() {
        groups.push(group);
        match t.raw.as_str() {
            "<<" | "{" => {
                stack.push(group);
                group = if t.raw == "<<" {
                    Some(group.unwrap_or(i))
                } else {
                    None
                };
            }
            ">>" | "}" => group = stack.pop().flatten(),
            _ => {}
        }
    }
    groups
}

impl ScoreIndex {
    /// Compare indexed sequential voices only where their staves start together.
    pub fn staff_mismatches(&self) -> Vec<StaffMismatch> {
        if self.staves.len() < 2 || self.measure_count().is_err() {
            return vec![];
        }
        let syntax = Syntax::new(self.source());
        let groups = parallel_groups(&syntax);
        let tokens = &syntax.tokens;
        let mut ends: Vec<_> = tokens
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                if t.command() != Some("repeat")
                    || !matches!(tokens.get(i + 1)?.raw.as_str(), "volta" | "\"volta\"")
                {
                    return None;
                }
                Some((
                    tokens[syntax.close.get(i + 3).copied().flatten()?].byte_start,
                    t.byte_start,
                ))
            })
            .collect();
        let starts: Vec<_> = ends.iter().map(|&(_, start)| start).collect();
        ends.sort_unstable();
        let mut parallel = BTreeMap::<usize, Vec<Timeline>>::new();
        for (staff, &declaration) in self.staves.iter().zip(&self.staff_declarations) {
            if let Some(group) = groups[declaration] {
                if let Some(line) = timeline(self, staff, tokens, &ends, &starts) {
                    parallel.entry(group).or_default().push(line);
                }
            }
        }
        let mut issues = vec![];
        for lines in parallel.values().filter(|lines| lines.len() > 1) {
            compare(lines, &mut issues);
        }
        issues.sort_by_key(|issue| {
            (
                issue.repeat_end.or(issue.repeat_start).unwrap_or(u32::MAX),
                issue.start,
            )
        });
        issues
    }
}

fn spread(times: &[MeterFraction]) -> Option<MeterFraction> {
    let mut low = *times.first()?;
    let mut high = low;
    for &time in times {
        if time.exceeds(high) {
            high = time;
        }
        if low.exceeds(time) {
            low = time;
        }
    }
    if high == low {
        return None;
    }
    high.distance(low)
}

fn mismatch(
    lines: &[&Timeline],
    start: usize,
    end: usize,
    checkpoint: (usize, Boundary),
    times: &[MeterFraction],
    totals: bool,
) -> Option<StaffMismatch> {
    let (at, boundary) = checkpoint;
    let delta = spread(times)?;
    let mut values = Vec::with_capacity(lines.len());
    for (line, &elapsed) in lines.iter().zip(times) {
        let value = if !totals {
            line.bars[start].length
        } else if boundary == Boundary::Finish {
            elapsed
        } else {
            // Only the highlighted measures contribute to the displayed total.
            let until = line.bars[end].elapsed;
            match start.checked_sub(1) {
                Some(before) => until.distance(line.bars[before].elapsed)?,
                None => until,
            }
        };
        values.push(value);
    }
    let unit = [4, 8, 16]
        .into_iter()
        .find(|unit| {
            values
                .iter()
                .chain([&delta])
                .all(|v| unit % v.denominator == 0)
        })
        .unwrap_or(4);
    let staves = lines
        .iter()
        .zip(values)
        .map(|(line, value)| StaffDuration {
            staff: label(line.staff),
            value: value.in_units(unit),
        })
        .collect();
    let span = lines
        .iter()
        .filter_map(|line| line.bars.get(start))
        .next()?
        .measure
        .span;
    Some(StaffMismatch {
        start: start as u32 + 1,
        end: end as u32 + 1,
        repeat_end: (boundary == Boundary::End).then_some(at as u32 + 1),
        repeat_start: (boundary == Boundary::Start).then_some(at as u32 + 2),
        difference: delta.in_units(unit),
        span,
        unit,
        totals,
        staves,
        origins: vec![],
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Boundary {
    End,
    Start,
    Finish,
}

impl Boundary {
    fn origin(self, bar: &Bar) -> Option<usize> {
        match self {
            Self::End => bar.repeat_end,
            Self::Start => bar.next_repeat,
            Self::Finish => None,
        }
    }
}

fn compare(lines: &[Timeline], issues: &mut Vec<StaffMismatch>) {
    // Only staves declaring a boundary participate in its comparison. The
    // final checkpoint still covers every staff, including shorter ones.
    let mut groups = BTreeMap::<Vec<usize>, Vec<(usize, Boundary)>>::new();
    let max = lines.iter().map(|line| line.bars.len()).max().unwrap();
    let mut active: Vec<_> = (0..lines.len()).collect();
    for i in 0..max {
        active.retain(|&index| i < lines[index].bars.len());
        for boundary in [Boundary::End, Boundary::Start] {
            let participants: Vec<_> = active
                .iter()
                .copied()
                .filter(|&index| boundary.origin(&lines[index].bars[i]).is_some())
                .collect();
            if participants.len() >= 2 {
                groups.entry(participants).or_default().push((i, boundary));
            }
        }
    }
    groups
        .entry((0..lines.len()).collect())
        .or_default()
        .push((max - 1, Boundary::Finish));
    for (participants, checkpoints) in groups {
        let selected: Vec<_> = participants.iter().map(|&i| &lines[i]).collect();
        compare_boundaries(&selected, &checkpoints, issues);
    }
}

fn compare_boundaries(
    lines: &[&Timeline],
    checkpoints: &[(usize, Boundary)],
    issues: &mut Vec<StaffMismatch>,
) {
    let min = lines.iter().map(|line| line.bars.len()).min().unwrap();
    let mut first = 0;
    let mut previous: Option<usize> = None;
    let mut times = Vec::with_capacity(lines.len());
    for &(i, boundary) in checkpoints {
        // Only differences since the last common downbeat can affect this boundary.
        if let Some(j) = (first..min.min(i + 1)).rev().find(|&j| aligned(lines, j)) {
            first = j + 1;
            previous = None;
        }
        times.clear();
        if i >= min {
            times.extend(lines.iter().map(|line| line.bars.last().unwrap().elapsed));
            issues.extend(mismatch(lines, first, i, (i, boundary), &times, true));
            continue;
        }
        times.extend(lines.iter().map(|line| line.bars[i].elapsed));
        let mut changes = (first..=i).filter(|&j| {
            lines
                .iter()
                .any(|line| line.bars[j].length != lines[0].bars[j].length)
        });
        if let Some(start) = changes.next() {
            let mut end = changes.next_back().unwrap_or(start);
            // A repeat can still carry an earlier difference. Include it in
            // the range when a later measure adds to the drift.
            let carried = previous.filter(|_| boundary != Boundary::Finish);
            let totals = carried.is_some()
                || lines.iter().any(|line| {
                    line.bars[start..=end]
                        .iter()
                        .any(|bar| bar.length != line.bars[start].length)
                });
            let start = carried.map_or(start, |index| issues[index].start as usize - 1);
            if !totals {
                while end + 1 < min
                    && lines.iter().all(|line| {
                        let bar = &line.bars[end + 1];
                        bar.length == line.bars[start].length
                            && bar.repeat_end.is_none()
                            && bar.next_repeat.is_none()
                    })
                {
                    end += 1;
                }
            }
            first = end + 1;
            if let Some(issue) = mismatch(lines, start, end, (i, boundary), &times, totals) {
                previous = Some(issues.len());
                issues.push(issue);
            }
        }
        // Unchanged drift still affects subsequent boundaries.
        if let Some(index) = previous {
            issues[index]
                .origins
                .extend(lines.iter().filter_map(|line| {
                    let bar = &line.bars[i];
                    Some((boundary, boundary.origin(bar)?, bar.elapsed))
                }));
        }
    }
}

fn aligned(lines: &[&Timeline], i: usize) -> bool {
    lines
        .iter()
        .all(|line| line.bars[i].elapsed == lines[0].bars[i].elapsed)
}

#[cfg(test)]
#[path = "../../../tests/index/rhythm/alignment.rs"]
mod tests;
