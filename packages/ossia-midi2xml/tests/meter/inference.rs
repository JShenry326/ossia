use super::infer_meter_grid;
use crate::{PerformanceNote, PulseCandidates, PulseTrack};

#[path = "inference/changes.rs"]
mod changes;
#[path = "inference/grouping.rs"]
mod grouping;
#[path = "inference/pulse.rs"]
mod pulse;
#[path = "inference/recovery.rs"]
mod recovery;
