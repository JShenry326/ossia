//! Encode the public subset of a score for the static website publisher.
use ossia_library::{SampleInstrument, ScorePackage};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    io::{self, Cursor, Write},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Publication {
    source: String,
    zh: String,
    en: String,
    instruments: BTreeMap<String, SampleInstrument>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input: Publication = serde_json::from_reader(io::stdin().lock())?;
    let score = ScorePackage::basic(
        input.source.into_bytes(),
        input.zh,
        input.en,
        input.instruments,
    )?;
    let mut zip = Cursor::new(Vec::new());
    score.write(&mut zip)?;
    io::stdout().lock().write_all(zip.get_ref())?;
    Ok(())
}
