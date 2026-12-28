use ossia_library::*;
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[path = "native_library/editing.rs"]
mod editing;
#[path = "native_library/expectations.rs"]
mod expectations;
#[path = "native_library/imports.rs"]
mod imports;
#[path = "native_library/outputs.rs"]
mod outputs;
