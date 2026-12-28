use ossia_models::copisteria::{
    assign_staff, bar_events, box_staves, build_box_systems, correct_system_links, decode_rhythm,
    decode_system_links, fill_box_gaps, find_staves, ink_mask, ink_run, interpret_context,
    merge_detections, objectness_peaks, page_features, prepare_gray, read_context, snap_box_bars,
    system_link_probabilities, unframe_page, Array, BarState, Detection, Detector, EventKind,
    Evidence, EvidenceInput, ModelMetadata, RhythmEvent, SymbolDetector,
};
use std::path::PathBuf;

#[path = "native/assembly.rs"]
mod assembly;
#[path = "native/context.rs"]
mod context;
#[path = "native/detection.rs"]
mod detection;
#[path = "native/real_page.rs"]
mod real_page;
#[path = "native/recognition.rs"]
mod recognition;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("OSSIA_COPISTERIA_FIXTURES").expect("fixture path")).join(name)
}
