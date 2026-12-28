use super::{quantize_piano_performance, simplify_piano_runs};
use crate::{quantize_notes, simplify_melody_gaps, NotationGrid, PerformanceNote, QuantizedNote};

#[path = "quantization/articulation.rs"]
mod articulation;
#[path = "quantization/attacks.rs"]
mod attacks;
#[path = "quantization/piano_runs.rs"]
mod piano_runs;
#[path = "quantization/resolution.rs"]
mod resolution;
#[path = "quantization/triplets.rs"]
mod triplets;
#[path = "quantization/voices.rs"]
mod voices;

fn quantize_piano(
    grid: &NotationGrid,
    input: &[PerformanceNote],
    pedal: &[crate::PerformancePedal],
    single_hand: bool,
) -> Result<(crate::QuantizedNotes, usize), ossia_types::AppError> {
    super::quantize_piano_performance(
        grid,
        input,
        pedal,
        single_hand.then_some(0),
        &[crate::TimeSignature {
            tick: 0,
            numerator: 4,
            denominator: 4,
        }],
        0,
    )
}

fn performed(pitch: u8, start: u64, end: u64) -> PerformanceNote {
    PerformanceNote {
        pitch,
        velocity: 72,
        start_seconds: start as f64 / 480.0,
        end_seconds: end as f64 / 480.0,
    }
}

fn piano_grid(notes: &[PerformanceNote]) -> crate::QuantizedNotes {
    let grid = NotationGrid::new(vec![0.0, 1.0], vec![0.0, 1.0]).unwrap();
    quantize_piano(&grid, notes, &[], false).unwrap().0
}

fn written_voices(notes: &[QuantizedNote]) -> Vec<(usize, usize, u64)> {
    let xml = crate::write_musicxml(
        notes,
        &[crate::TimeSignature {
            tick: 0,
            numerator: 4,
            denominator: 4,
        }],
    )
    .unwrap();
    let doc = roxmltree::Document::parse(&xml).unwrap();
    doc.descendants()
        .filter(|n| n.has_tag_name("note") && n.children().any(|x| x.has_tag_name("pitch")))
        .map(|n| {
            let field = |name: &str| {
                n.children()
                    .find(|x| x.has_tag_name(name))
                    .unwrap()
                    .text()
                    .unwrap()
            };
            (
                field("staff").parse().unwrap(),
                field("voice").parse().unwrap(),
                field("duration").parse().unwrap(),
            )
        })
        .collect()
}
