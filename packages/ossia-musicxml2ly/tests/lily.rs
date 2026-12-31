use super::*;
use crate::duration::DurationType;
use crate::stream::StreamEvent;

#[path = "lily/articulation.rs"]
mod articulation;
#[path = "lily/notation.rs"]
mod notation;
#[path = "lily/spanners.rs"]
mod spanners;
#[path = "lily/timing.rs"]
mod timing;
#[path = "lily/voices.rs"]
mod voices;

fn written(stream: &Stream) -> String {
    let wrapped;
    let score = match stream.kind() {
        StreamKind::Score => stream,
        kind => {
            let mut part = stream.clone();
            if matches!(kind, StreamKind::Voice | StreamKind::Measure) {
                part = Stream::from_events(StreamKind::Part, vec![StreamEvent::new(0.0, part)]);
            }
            wrapped = Stream::from_events(StreamKind::Score, vec![StreamEvent::new(0.0, part)]);
            &wrapped
        }
    };
    to_lilypond_with_layout(score.clone(), false).unwrap()
}

fn assert_in_order(text: &str, fragments: &[&str]) {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut rest = normalized.as_str();
    for fragment in fragments {
        rest = rest
            .split_once(fragment)
            .unwrap_or_else(|| panic!("missing {fragment:?} in {rest:?}"))
            .1;
    }
}

fn quarter(name: &str) -> Note {
    Note::from_name(name)
        .unwrap()
        .with_duration(Duration::quarter())
}

fn metered_part(lengths: &[f64], beats: u32) -> Stream {
    let mut part = Stream::with_kind(StreamKind::Part);
    for (index, length) in lengths.iter().enumerate() {
        let mut measure = Stream::with_kind(StreamKind::Measure);
        measure.set_number(index as i32 + 1);
        if index == 0 {
            measure.insert(0.0, TimeSignature::new(beats, 4).unwrap());
        }
        measure.insert(0.0, Rest::new(Duration::new(*length).unwrap()));
        part.insert(part.end_offset(), measure);
    }
    part
}
