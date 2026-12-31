mod copisteria;
mod homr;
mod local;
pub(super) use super::model_services as services;

use crate::Result;
use ossia_engine::RunContext;
use ossia_types::{ContentHash, Diagnostic, OmrSourceFormat};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(crate) fn transcribe(
    home: &Path,
    format: OmrSourceFormat,
    input: &[u8],
    context: &RunContext,
) -> Result<(Vec<u8>, Vec<Diagnostic>)> {
    let service = context
        .model_service
        .as_deref()
        .ok_or_else(|| crate::invalid("model service was not selected"))?;
    match service {
        "audiveris" => local::transcribe(home, format, input, context),
        "copisteria" => copisteria::transcribe(home, format, input, context),
        "homr" => homr::transcribe(home, format, input, context),
        _ => Err(crate::invalid(format!(
            "Unsupported score transcription service '{service}'"
        ))),
    }
}

pub(crate) fn retain_musicxml(
    home: &Path,
    input: &[u8],
    musicxml: &[u8],
    service: &str,
) -> std::io::Result<PathBuf> {
    let path = home.join("imports").join("omr").join(format!(
        "{}-{}-{}.musicxml",
        ContentHash::of(input),
        service,
        ContentHash::of(musicxml)
    ));
    fs::create_dir_all(path.parent().expect("OMR import directory"))?;
    fs::write(&path, musicxml)?;
    Ok(path)
}

#[cfg(test)]
#[path = "../../../tests/core/omr.rs"]
mod tests;
