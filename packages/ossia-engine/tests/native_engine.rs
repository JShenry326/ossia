use ossia_engine::*;
use serde_json::json;
use std::{fs, path::PathBuf, time::Duration};

#[path = "native_engine/conversion.rs"]
mod conversion;
#[path = "native_engine/instruments.rs"]
mod instruments;
#[path = "native_engine/musicxml.rs"]
mod musicxml;
#[path = "native_engine/pdf.rs"]
mod pdf;
#[path = "native_engine/playback.rs"]
mod playback;
#[path = "native_engine/slurs.rs"]
mod slurs;
