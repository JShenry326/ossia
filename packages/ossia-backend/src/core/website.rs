//! Resolve source-free website handshakes against verified publications.
use super::*;
use ossia_library::{ScorePackage, WebsiteImport};
use serde::Deserialize;
use std::{io::Read, time::Duration};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Lookup {
    slug: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    slug: String,
    revision: ContentHash,
    snapshot: Value,
}

#[derive(Deserialize)]
struct Localized {
    zh: String,
    en: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(untagged)]
enum Publication {
    Package {
        package: String,
        sha256: ContentHash,
        bytes: u64,
    },
    Legacy(Source),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Source {
    source: String,
    source_hash: ContentHash,
    #[serde(default)]
    instruments: std::collections::BTreeMap<String, SampleInstrument>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    schema_version: u32,
    slug: String,
    revision: ContentHash,
    title: Localized,
    import: Option<Publication>,
    #[serde(default)]
    render: Value,
}

fn check_slug(slug: &str) -> Result<()> {
    if slug.len() > 128
        || slug.split('-').any(|part| {
            part.is_empty()
                || !part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
    {
        return Err(invalid("invalid published score identifier"));
    }
    Ok(())
}

fn unavailable(error: impl std::fmt::Display) -> AppError {
    AppError::new(ErrorCode::RuntimeUnavailable, error.to_string())
}

#[cfg(all(debug_assertions, any(target_os = "macos", windows)))]
fn development_root(home: &Path) -> Option<&'static Path> {
    // The same backend may be started by the CLI, dev server or Finder.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2)?;
    // Windows canonicalizes the runtime directory with a verbatim prefix.
    // Resolve the checkout only, never follow a library symlink into another home.
    let checkout = root.canonicalize().ok()?;
    (path_text(home) == path_text(checkout.join(".ossia"))).then_some(root)
}

#[cfg(all(debug_assertions, any(target_os = "macos", windows)))]
fn development_file(root: &Path, slug: &str, file: &str, max: u64) -> Result<Vec<u8>> {
    check_slug(slug)?;
    if !matches!(file, "manifest.json" | "score.ly" | "score.ossia") {
        return Err(invalid("invalid publication asset"));
    }
    let path = root.join("website/public/scores").join(slug).join(file);
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(unavailable)?
        .take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(unavailable)?;
    if bytes.is_empty() || bytes.len() as u64 > max {
        return Err(invalid("invalid published score size"));
    }
    Ok(bytes)
}

fn download(
    client: &reqwest::blocking::Client,
    slug: &str,
    file: &str,
    max: u64,
) -> Result<Vec<u8>> {
    let response = client
        .get(format!("https://ossia.apporz.com/scores/{slug}/{file}"))
        .send()
        .map_err(unavailable)?;
    if response.status() != reqwest::StatusCode::OK {
        return Err(unavailable(format!(
            "Cannot fetch published {file}: {}",
            response.status()
        )));
    }
    let mut bytes = Vec::new();
    response
        .take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(unavailable)?;
    if bytes.is_empty() || bytes.len() as u64 > max {
        return Err(invalid("invalid published score size"));
    }
    Ok(bytes)
}

/// Serialize competing attempts for one score without blocking unrelated launches.
#[derive(Default)]
pub(super) struct Imports(Mutex<HashMap<ContentHash, std::sync::Weak<Mutex<()>>>>);

impl Imports {
    pub(super) fn for_score(&self, hash: &ContentHash) -> Result<Arc<Mutex<()>>> {
        let mut entries = self.0.lock().map_err(storage)?;
        entries.retain(|_, lock| lock.strong_count() != 0);
        if let Some(lock) = entries.get(hash).and_then(std::sync::Weak::upgrade) {
            return Ok(lock);
        }
        let lock = Arc::new(Mutex::new(()));
        entries.insert(hash.clone(), Arc::downgrade(&lock));
        Ok(lock)
    }
}

impl Runtime {
    pub(super) fn restore_pending_website(&self, id: DocumentId) -> Result<()> {
        if let Some(snapshot) = self.library.pending_website_snapshot(id)? {
            self.import_score_memory(id, snapshot)?;
            self.library.finish_website_import(id)?;
        }
        Ok(())
    }

    // Older bridges send only a slug. Require the full handshake before resolving a match.
    pub(crate) fn website_lookup(&self, request: Lookup) -> Result<Value> {
        check_slug(&request.slug)?;
        Ok(json!({"documentId":null}))
    }

    pub(crate) fn website_import(&self, request: Request) -> Result<Value> {
        self.import_published(request, |slug, file, limit| {
            // Never accept a source path or server from a link or browser.
            #[cfg(all(debug_assertions, any(target_os = "macos", windows)))]
            if let Some(root) = development_root(self.library.home()) {
                return development_file(root, slug, file, limit);
            }
            let client = reqwest::blocking::Client::builder()
                .https_only(true)
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(20))
                .build()
                .map_err(unavailable)?;
            download(&client, slug, file, limit)
        })
    }

    fn import_published(
        &self,
        request: Request,
        fetch: impl Fn(&str, &str, u64) -> Result<Vec<u8>>,
    ) -> Result<Value> {
        let Request {
            slug,
            revision,
            mut snapshot,
        } = request;
        check_slug(&slug)?;
        self.available()?;
        // v1 clients reject unknown snapshot keys but allow new playback preferences.
        // Persist the room with instrument settings, outside practice memory.
        let reverb = snapshot
            .get_mut("tempo")
            .and_then(Value::as_object_mut)
            .and_then(|tempo| tempo.remove("reverb"))
            .map(decode)
            .transpose()?
            .unwrap_or_else(|| ScoreSettings::default().reverb);
        Self::validate_import_memory(&snapshot)?;
        let score = {
            let manifest: Manifest =
                serde_json::from_slice(&fetch(&slug, "manifest.json", 2 * 1024 * 1024)?)
                    .map_err(|_| invalid("invalid website score manifest"))?;
            if manifest.schema_version != 1
                || manifest.slug != slug
                || manifest.revision != revision
            {
                return Err(AppError::new(
                    ErrorCode::Conflict,
                    "published score changed; reload the score page",
                ));
            }
            match manifest.import {
                Some(Publication::Package {
                    package,
                    sha256,
                    bytes,
                }) if package == "score.ossia" => {
                    if bytes == 0 || bytes > ossia_library::MAX_WEBSITE_PACKAGE_BYTES {
                        return Err(invalid("invalid published package size"));
                    }
                    let data = fetch(&slug, "score.ossia", bytes)?;
                    if data.len() as u64 != bytes || ContentHash::of(&data) != sha256 {
                        return Err(invalid("website package failed integrity check"));
                    }
                    let score = ScorePackage::read_website(std::io::Cursor::new(data))?;
                    if !score.is_basic()
                        || score.title(true) != manifest.title.zh
                        || score.title(false) != manifest.title.en
                        || manifest.render["manifest"]["sourceHash"].as_str()
                            != Some(score.source_hash().as_str())
                    {
                        return Err(invalid("website package does not match publication"));
                    }
                    score
                }
                Some(Publication::Legacy(source)) if source.source == "score.ly" => {
                    let bytes = fetch(&slug, "score.ly", ossia_library::MAX_PACKAGE_SOURCE_BYTES)?;
                    if ContentHash::of(&bytes) != source.source_hash
                        || std::str::from_utf8(&bytes).is_err()
                    {
                        return Err(invalid("website source failed integrity check"));
                    }
                    ScorePackage::basic(
                        bytes,
                        manifest.title.zh,
                        manifest.title.en,
                        source.instruments,
                    )?
                }
                _ => {
                    return Err(AppError::new(
                        ErrorCode::Forbidden,
                        "score unavailable for import",
                    ));
                }
            }
        };
        let hash = score.source_hash();
        if snapshot["sourceHash"]
            .as_str()
            .is_some_and(|value| value != hash.as_str())
        {
            return Err(invalid("practice snapshot belongs to a different source"));
        }
        let lock = self.website_imports.for_score(hash)?;
        let _guard = lock.lock().map_err(storage)?;
        let origin = WebsiteImport {
            slug,
            revision,
            snapshot,
            reverb,
        };
        let copy = self.library.import_website_package(
            score,
            self.ui_language() == Some(UiLanguage::ZhCn),
            &origin,
            || self.available(),
        )?;
        let id = copy.document_id;
        let existing = copy.existing;
        if existing {
            self.restore_pending_website(id)?;
        } else {
            self.check_new_package(copy, None)?;
        }
        Ok(json!({"documentId":id,"existing":existing}))
    }
}

#[cfg(test)]
#[path = "../../tests/core/website.rs"]
mod tests;
