use ossia_engine::*;
use ossia_score::{build_index, build_layout, selection_geometry, SvgPage};
use std::{fs, path::PathBuf};

#[path = "native_selection/source_bounds.rs"]
mod source_bounds;
#[path = "native_selection/source_identity.rs"]
mod source_identity;
#[path = "native_selection/staccato.rs"]
mod staccato;
#[path = "native_selection/tablature.rs"]
mod tablature;
