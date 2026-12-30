//! Local files are inspected before confirmation. Never trust a path supplied by a web page.
use super::*;
use crate::score_package::{MAX_COMPRESSED_BYTES, MAX_FILE_BYTES, Package};
use ossia_library::ScorePackage;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek},
    path::PathBuf,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OpenFile {
    path: PathBuf,
    confirm: Option<ContentHash>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PackageImport {
    path: PathBuf,
    confirmation: Option<ContentHash>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacySource {
    ly: String,
    title: Bilingual,
    instruments: std::collections::BTreeMap<String, SampleInstrument>,
}

#[derive(Deserialize)]
struct Bilingual {
    zh: String,
    en: String,
}

struct Offline {
    score: ScorePackage,
    label: String,
    memory: Option<Value>,
    reverb: Option<Option<Reverb>>,
}

impl Offline {
    fn read(mut file: File, zh: bool) -> Result<Self> {
        let mut magic = [0; 2];
        file.read_exact(&mut magic)
            .map_err(|_| invalid("empty Ossia file"))?;
        file.rewind().map_err(storage)?;
        if magic == *b"PK" {
            let score = ScorePackage::read(file)?;
            return Ok(Self {
                label: score.title(zh).to_owned(),
                score,
                memory: None,
                reverb: None,
            });
        }
        if file.metadata().map_err(storage)?.len() > MAX_COMPRESSED_BYTES as u64 {
            return Err(invalid("oversized legacy Ossia file"));
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(storage)?;
        let mut old = Package::decode_file(&bytes, MAX_FILE_BYTES)?;
        let embedded: LegacySource = decode(
            old.embedded
                .take()
                .ok_or_else(|| invalid("missing source"))?,
        )?;
        let score = ScorePackage::basic(
            embedded.ly.into_bytes(),
            embedded.title.zh,
            embedded.title.en,
            embedded.instruments,
        )?;
        if old.snapshot["sourceHash"].as_str() != Some(score.source_hash().as_str()) {
            return Err(invalid("invalid source digest"));
        }
        let reverb = old
            .snapshot
            .get_mut("tempo")
            .and_then(Value::as_object_mut)
            .and_then(|v| v.remove("reverb"))
            .map(decode)
            .transpose()?;
        Runtime::validate_import_memory(&old.snapshot)?;
        Ok(Self {
            score,
            label: old.slug,
            memory: Some(old.snapshot),
            reverb,
        })
    }
}

impl Runtime {
    pub(crate) fn import_local_package(&self, args: PackageImport) -> Result<Value> {
        let result = self.open_local_package(OpenFile {
            path: args.path,
            confirm: args.confirmation,
        })?;
        if let Some(id) = result.get("documentId") {
            return Ok(json!({"kind":"score-package", "state":"done", "documentId":id}));
        }
        Ok(json!({
            "kind":"score-package", "state":"needs-confirmation",
            "slug":result["slug"], "confirmation":result["digest"]
        }))
    }

    pub(crate) fn open_local_package(&self, args: OpenFile) -> Result<Value> {
        if !args.path.is_absolute()
            || !args.path.symlink_metadata().map_err(storage)?.is_file()
            || !args
                .path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("ossia"))
        {
            return Err(invalid("expected a local .ossia file"));
        }
        // Copy into a private file so replacement during inspection cannot change what we import.
        let mut file = tempfile::tempfile().map_err(storage)?;
        let mut input = File::open(args.path)
            .map_err(storage)?
            .take(crate::score_package::MAX_PACKAGE_BYTES + 1);
        if std::io::copy(&mut input, &mut file).map_err(storage)?
            > crate::score_package::MAX_PACKAGE_BYTES
        {
            return Err(invalid("oversized Ossia file"));
        }
        self.open_package(file, args.confirm)
    }

    pub(crate) fn open_package(
        &self,
        mut file: File,
        confirm: Option<ContentHash>,
    ) -> Result<Value> {
        self.available()?;
        file.rewind().map_err(storage)?;
        let mut hash = Sha256::new();
        let mut buffer = vec![0; 128 * 1024];
        loop {
            let n = file.read(&mut buffer).map_err(storage)?;
            if n == 0 {
                break;
            }
            hash.update(&buffer[..n]);
        }
        let digest = ContentHash::from_digest(hash.finalize().into());
        if confirm.as_ref().is_some_and(|h| *h != digest) {
            return Err(invalid("score package changed before confirmation"));
        }
        file.rewind().map_err(storage)?;
        let zh = self.ui_language() == Some(UiLanguage::ZhCn);
        let Offline {
            score,
            label,
            memory,
            reverb,
        } = Offline::read(file, zh).map_err(|mut error| {
            // Only decode errors describe the file. A failed confirmation or import does not.
            if matches!(
                error.code,
                ErrorCode::InvalidInput | ErrorCode::InvalidRequest
            ) && error.detail.is_none()
            {
                error.detail = Some(json!({"reason": "packageInvalid"}));
            }
            error
        })?;
        let lock = self.website_imports.for_score(score.source_hash())?;
        let _guard = lock.lock().map_err(storage)?;
        if confirm.is_none() {
            if let Some(id) = self.library.find_score_package(&score)? {
                self.restore_pending_website(id)?;
                return Ok(json!({"documentId": id}));
            }
            return Ok(json!({"slug":label,"digest":digest}));
        }
        let copy =
            self.library
                .import_score_package(score, zh, context::validate_annotations, || {
                    self.available()
                })?;
        let id = copy.document_id;
        if copy.existing {
            self.restore_pending_website(id)?;
        } else {
            if let Some(reverb) = reverb {
                let mut settings = self.library.score_settings(id)?;
                settings.reverb = reverb;
                self.library.save_score_settings(id, settings)?;
            }
            self.check_new_package(copy, memory)?;
        }
        Ok(json!({"documentId":id}))
    }

    pub(super) fn check_new_package(
        &self,
        copy: ossia_library::CopiedScore,
        memory: Option<Value>,
    ) -> Result<()> {
        let id = copy.document_id;
        let hash = copy.workspace_hash.clone();
        self.publish_copy(copy);
        // The document already exists. A failed check leaves the editable workspace intact.
        let mut job = self.check(
            CheckArgs {
                document_id: Some(id),
                edit_id: None,
                expected_source_hash: hash.clone(),
                expect: None,
                reference: None,
                wait_ms: Some(0),
            },
            false,
        )?;
        for _ in 0..4 {
            if !matches!(job.state, JobState::Running | JobState::Queued) {
                break;
            }
            job = self.wait_for_job(job.job_id, Some(30_000))?;
        }
        if job.state == JobState::Done
            && self
                .library
                .get_document(id)?
                .last_successful_render
                .is_some_and(|r| r.source_hash == hash && !r.pages.is_empty())
        {
            self.library.finish_score_package(id, &hash)?;
        }
        if let Some(memory) = memory {
            self.import_score_memory(id, memory)?;
        }
        self.restore_pending_website(id)?;
        self.emit("document-changed", Some(id), Some(hash), json!({}));
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../tests/core/offline.rs"]
mod tests;
