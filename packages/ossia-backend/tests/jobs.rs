mod common;

use common::{Fixture, SOURCE, until, wait_job};
use ossia_backend::*;
use ossia_library::ImportRequest;
use serde_json::json;
use std::{path::Path, sync::atomic::Ordering};

#[path = "jobs/destinations.rs"]
mod destinations;
#[path = "jobs/outputs.rs"]
mod outputs;
#[path = "jobs/scheduling.rs"]
mod scheduling;
