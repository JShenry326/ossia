//! Algorithms for interpreting performance MIDI as written notation.

mod meter;
mod midi;
mod musicxml;
mod quantization;

pub use meter::beat_decode::{PulseCandidates, PulseTrack, decode_pulses};
pub use meter::{MeterGrid, infer_meter_grid};
pub use midi::{
    MidiKeySignatures, Performance, PerformancePedal, PerformanceSource, midi_key_signatures,
    midi_named_piano_hands, read_performance_midi, read_selected_performance_midi,
};
pub use midi::{midi_notation_grid, midi_notation_grid_with_meter, quantized_midi_grid};
pub use musicxml::{
    KeySignature, NotationPart, TimeSignature, write_musicxml_parts,
    write_musicxml_parts_with_keys, write_musicxml_with_metadata, write_musicxml_with_pickup,
};
pub use ossia_types::NotationInstrument;
pub use quantization::{
    InferredPlayback, NotationGrid, PerformanceNote, QuantizedNote, QuantizedNotes, quantize_drums,
    quantize_notes, quantize_piano_performance, simplify_melody_gaps,
};

#[cfg(test)]
pub(crate) use musicxml::write_musicxml;
