//! Shareable score snapshots. Workspace and versions are captured independently,
//! and the ordered version list defines ancestry without exposing library IDs.
use crate::*;
use codec::{Entries, Manifest};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    io::Seek,
};

mod capture;
pub use capture::PackageCapture;
mod codec;
mod import;

#[cfg(test)]
#[path = "../tests/snapshot.rs"]
mod tests;

const STAGING: &str = "imports/score-copies";

/// A validated, immutable archive snapshot, including staged history entries.
pub struct ScorePackage {
    manifest: Manifest,
    source: Vec<u8>,
    versions: Vec<Revision>,
    entries: Entries,
}

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Revision {
    seq: u64,
    source_hash: ContentHash,
    origin: VersionOrigin,
    author: String,
    summary: String,
    created_at: String,
}

impl From<&Version> for Revision {
    fn from(v: &Version) -> Self {
        Self {
            seq: v.seq,
            source_hash: v.source_hash.clone(),
            origin: v.origin,
            author: v.author.clone(),
            summary: v.summary.clone(),
            created_at: v.created_at.clone(),
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Notes {
    annotations: Vec<SelectionAnnotation>,
}

impl Notes {
    fn check_limits(&self) -> Result<()> {
        if self.annotations.len() > MAX_PACKAGE_ANNOTATIONS
            || self.annotations.iter().any(|a| {
                a.targets.len() > MAX_PACKAGE_TARGETS || a.text.len() > MAX_PACKAGE_TEXT_BYTES
            })
        {
            return Err(AppError::invalid("annotations exceed limits"));
        }
        Ok(())
    }
}

#[derive(Default)]
struct Marks {
    notes: Notes,
    strokes: Vec<DrawingStroke>,
}

impl ScorePackage {
    /// Exact selected source bytes, independently of history.
    pub fn source(&self) -> &[u8] {
        &self.source
    }
    /// Digest of the selected source.
    pub fn source_hash(&self) -> &ContentHash {
        &self.manifest.source_hash
    }
    /// Resolve the bilingual publication title for the active language.
    pub fn title(&self, zh: bool) -> &str {
        if zh {
            &self.manifest.title.zh
        } else {
            &self.manifest.title.en
        }
    }
    /// Portable score instruments, excluding local playback preferences.
    pub fn instruments(&self) -> &BTreeMap<String, SampleInstrument> {
        &self.manifest.instruments
    }
    /// Only minimal packages can serve as public website sources.
    pub fn is_basic(&self) -> bool {
        !self.manifest.annotations && !self.manifest.drawing && !self.manifest.history
    }
    fn settings(&self) -> ScoreSettings {
        ScoreSettings {
            instruments: self.instruments().clone(),
            revision: 1,
            ..Default::default()
        }
    }
}

/// A resolved score and source-bound annotations for its runtime.
pub struct CopiedScore {
    pub document_id: DocumentId,
    pub title: String,
    pub workspace_hash: ContentHash,
    pub annotations: Vec<SelectionAnnotation>,
    pub existing: bool,
}
