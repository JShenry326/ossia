//! The ZIP namespace is closed. Consume exactly the entries declared by the
//! manifest, without using archive paths for filesystem writes.
use super::*;
use std::io::{Read, Seek, SeekFrom, Write};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

const MAX_ENTRIES: usize = 32_768;
const BLOCK_BYTES: usize = 128 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Manifest {
    pub version: u32,
    pub title: Title,
    pub source_hash: ContentHash,
    pub instruments: BTreeMap<String, SampleInstrument>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub annotations: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drawing: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub history: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_version: Option<u64>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Title {
    pub zh: String,
    pub en: String,
}

pub(super) fn validate_history_length(len: usize) -> Result<()> {
    if !(1..=MAX_ENTRIES).contains(&len) {
        return Err(AppError::invalid("invalid Ossia history length"));
    }
    Ok(())
}

fn validate_history(versions: &[Revision], manifest: &Manifest) -> Result<()> {
    if manifest.history {
        validate_history_length(versions.len())?;
    }
    let mut previous = 0;
    for v in versions {
        if v.seq <= previous || v.seq >= i64::MAX as u64 {
            return Err(AppError::invalid("invalid Ossia history order"));
        }
        previous = v.seq;
    }
    if let Some(seq) = manifest.selected_version
        && versions
            .last()
            .is_none_or(|v| v.seq != seq || v.source_hash != manifest.source_hash)
    {
        return Err(AppError::invalid("invalid selected Ossia version"));
    }
    Ok(())
}

fn invalid(_: impl std::fmt::Display) -> AppError {
    AppError::invalid("invalid Ossia ZIP archive")
}

fn limit(name: &str) -> u64 {
    if name.ends_with(".ly") {
        MAX_PACKAGE_SOURCE_BYTES
    } else {
        MAX_PACKAGE_RECORD_BYTES
    }
}

pub(super) fn validate_source(source: &[u8], hash: &ContentHash) -> Result<()> {
    if source.is_empty()
        || source.len() as u64 > MAX_PACKAGE_SOURCE_BYTES
        || source.contains(&0)
        || std::str::from_utf8(source).is_err()
        || &ContentHash::of(source) != hash
    {
        return Err(AppError::invalid("invalid Ossia source or digest"));
    }
    Ok(())
}

fn decode<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    serde_json::from_slice(bytes).map_err(|_| AppError::invalid("invalid Ossia package metadata"))
}

/// Owned materialized history. No archive path or caller file is held while
/// queued. Only the selected source and one history entry need to fit in RAM.
#[derive(Default)]
pub(super) struct Entries {
    dir: Option<tempfile::TempDir>,
    paths: BTreeMap<String, std::path::PathBuf>,
    bytes: u64,
}

impl Entries {
    pub fn add(&mut self, name: String, bytes: &[u8]) -> Result<()> {
        self.bytes += bytes.len() as u64;
        if self.bytes > MAX_PACKAGE_BYTES
            || self.paths.len() >= MAX_ENTRIES - 2
            || bytes.len() as u64 > limit(&name)
        {
            return Err(AppError::invalid("oversized Ossia package"));
        }
        if self.dir.is_none() {
            self.dir = Some(tempfile::tempdir().map_err(storage_error)?);
        }
        let path = self
            .dir
            .as_ref()
            .unwrap()
            .path()
            .join(self.paths.len().to_string());
        fs::write(&path, bytes).map_err(storage_error)?;
        self.paths.insert(name, path);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Result<Vec<u8>> {
        let path = self
            .paths
            .get(name)
            .ok_or_else(|| AppError::invalid("missing Ossia entry"))?;
        fs::read(path).map_err(storage_error)
    }

    pub fn marks(&self, manifest: &Manifest, seq: Option<u64>) -> Result<Marks> {
        let seq = seq.filter(|n| Some(*n) != manifest.selected_version);
        let mut marks = Marks::default();
        if manifest.annotations {
            marks.notes = decode(&self.get(&notes_path(seq))?)?;
        }
        if manifest.drawing {
            marks.strokes = decode(&self.get(&ink_path(seq))?)?;
        }
        Ok(marks)
    }
}

pub(super) fn notes_path(seq: Option<u64>) -> String {
    seq.map_or_else(
        || "annotations.json".into(),
        |n| format!("history/annotations/{n}.json"),
    )
}

pub(super) fn ink_path(seq: Option<u64>) -> String {
    seq.map_or_else(
        || "drawing.json".into(),
        |n| format!("history/drawings/{n}.json"),
    )
}

pub(super) fn source_path(hash: &ContentHash) -> String {
    format!("history/sources/{hash}.ly")
}

struct Reader<'a, R> {
    context: &'a RunContext,
    zip: ZipArchive<R>,
    left: u64,
    names: HashSet<String>,
}

impl<'a, R: Read + Seek> Reader<'a, R> {
    fn new(mut file: R, context: &'a RunContext, website: bool) -> Result<Self> {
        context.check()?;
        // Writer uses an ordinary single-disk ZIP with no archive comment.
        // Check the entry count before loading the central directory. zip's
        // name index can coalesce duplicate filenames.
        let len = file.seek(SeekFrom::End(0)).map_err(invalid)?;
        let max = if website {
            MAX_WEBSITE_PACKAGE_BYTES
        } else {
            MAX_PACKAGE_BYTES
        };
        if !(22..=max).contains(&len) {
            return Err(invalid("length"));
        }
        file.rewind().map_err(invalid)?;
        let mut magic = [0; 4];
        file.read_exact(&mut magic).map_err(invalid)?;
        file.seek(SeekFrom::End(-22)).map_err(invalid)?;
        let mut end = [0; 22];
        file.read_exact(&mut end).map_err(invalid)?;
        let count = usize::from(u16::from_le_bytes([end[10], end[11]]));
        let directory_size = u32::from_le_bytes(end[12..16].try_into().unwrap()) as u64;
        let offset = u32::from_le_bytes(end[16..20].try_into().unwrap()) as u64;
        if directory_size > MAX_PACKAGE_RECORD_BYTES
            || directory_size + offset + 22 != len
            || magic != *b"PK\x03\x04"
            || &end[..8] != b"PK\x05\x06\0\0\0\0"
            || end[8..10] != end[10..12]
            || end[20..] != [0, 0]
            || (website && count != 2)
            || count > MAX_ENTRIES
        {
            return Err(invalid("directory"));
        }
        let mut zip = ZipArchive::new(file).map_err(invalid)?;
        if zip.offset() != 0
            || zip.len() != count
            || zip.has_overlapping_entries().map_err(invalid)?
        {
            return Err(invalid("layout"));
        }
        let mut names = HashSet::new();
        for raw in zip.file_names_raw() {
            if raw.len() > 128
                || !names.insert(std::str::from_utf8(raw).map_err(invalid)?.to_owned())
            {
                return Err(invalid("entry"));
            }
        }
        if website
            && zip.by_name("manifest.json").map_err(invalid)?.size() > MAX_WEBSITE_MANIFEST_BYTES
        {
            return Err(invalid("oversized public manifest"));
        }
        Ok(Self {
            zip,
            context,
            left: max,
            names,
        })
    }

    fn entry(&mut self, name: &str) -> Result<Vec<u8>> {
        self.context.check()?;
        if !self.names.remove(name) {
            return Err(AppError::invalid("missing Ossia package entry"));
        }
        let file = self.zip.by_name(name).map_err(invalid)?;
        let size = file.size();
        if size > self.left
            || size > limit(name)
            || file.is_symlink()
            || file.encrypted()
            || !file.is_file()
        {
            return Err(invalid("entry"));
        }
        let mut bytes = Vec::new();
        let mut limited = file.take(size + 1);
        loop {
            self.context.check()?;
            let n = limited
                .by_ref()
                .take(BLOCK_BYTES as u64)
                .read_to_end(&mut bytes)
                .map_err(invalid)?;
            if n == 0 {
                break;
            }
        }
        if bytes.len() as u64 != size {
            return Err(invalid("size"));
        }
        self.left -= size;
        Ok(bytes)
    }

    fn marks(&mut self, package: &mut ScorePackage, seq: Option<u64>) -> Result<()> {
        if package.manifest.annotations {
            let name = notes_path(seq);
            let bytes = self.entry(&name)?;
            decode::<Notes>(&bytes)?.check_limits()?;
            package.entries.add(name, &bytes)?;
        }
        if package.manifest.drawing {
            let name = ink_path(seq);
            let bytes = self.entry(&name)?;
            let ink = Drawing {
                revision: 1,
                strokes: decode(&bytes)?,
            };
            documents::drawing::validate(&ink)?;
            package.entries.add(name, &bytes)?;
        }
        Ok(())
    }
}

impl ScorePackage {
    /// Build a minimal shareable score from published source and metadata.
    pub fn basic(
        source: Vec<u8>,
        zh: String,
        en: String,
        instruments: BTreeMap<String, SampleInstrument>,
    ) -> Result<Self> {
        let manifest = Manifest {
            version: 2,
            title: Title { zh, en },
            source_hash: ContentHash::of(&source),
            instruments,
            annotations: false,
            drawing: false,
            history: false,
            selected_version: None,
        };
        Self::new(source, manifest)
    }

    fn new(source: Vec<u8>, manifest: Manifest) -> Result<Self> {
        for title in [&manifest.title.zh, &manifest.title.en] {
            if title.trim().is_empty()
                || title.chars().count() > 200
                || title.chars().any(char::is_control)
            {
                return Err(AppError::invalid("invalid Ossia title"));
            }
        }
        validate_source(&source, &manifest.source_hash)?;
        let package = Self {
            source,
            manifest,
            versions: vec![],
            entries: Entries::default(),
        };
        documents::score_settings::validate(&package.settings())?;
        Ok(package)
    }

    /// Read and validate a v2 package without publishing any data.
    pub fn read(file: impl Read + Seek) -> Result<Self> {
        Self::read_with_context(file, &RunContext::default())
    }

    /// Read the package incrementally, interrupting decompression on cancellation.
    pub fn read_with_context(file: impl Read + Seek, context: &RunContext) -> Result<Self> {
        Self::decode_package(file, context, false)
    }

    /// Read only the two-file subset distributed by the website.
    pub fn read_website(file: impl Read + Seek) -> Result<Self> {
        Self::decode_package(file, &RunContext::default(), true)
    }

    fn decode_package(file: impl Read + Seek, context: &RunContext, website: bool) -> Result<Self> {
        let mut reader = Reader::new(file, context, website)?;
        let bytes = reader.entry("manifest.json")?;
        #[derive(Deserialize)]
        struct Header {
            version: u32,
        }
        if decode::<Header>(&bytes)?.version != 2 {
            return Err(AppError::unsupported("unsupported Ossia package version"));
        }
        let manifest: Manifest = decode(&bytes)?;
        let mut package = Self::new(reader.entry("score.ly")?, manifest)?;
        reader.marks(&mut package, None)?;
        if package.manifest.history {
            let bytes = reader.entry("history/versions.json")?;
            let versions: Vec<Revision> = decode(&bytes)?;
            package
                .entries
                .add("history/versions.json".into(), &bytes)?;
            validate_history(&versions, &package.manifest)?;
            let mut seen = HashSet::new();
            for v in &versions {
                context.check()?;
                if &v.source_hash != package.source_hash() && seen.insert(&v.source_hash) {
                    let name = source_path(&v.source_hash);
                    let bytes = reader.entry(&name)?;
                    validate_source(&bytes, &v.source_hash)?;
                    package.entries.add(name, &bytes)?;
                }
                if Some(v.seq) != package.manifest.selected_version {
                    reader.marks(&mut package, Some(v.seq))?;
                }
            }
            package.versions = versions;
        } else if package.manifest.selected_version.is_some() {
            return Err(AppError::invalid("selected version requires history"));
        }
        context.check()?;
        if !reader.names.is_empty() {
            return Err(AppError::invalid("unexpected Ossia package entry"));
        }
        Ok(package)
    }

    /// Produce deterministic bytes for identical snapshots.
    pub fn write(&self, writer: impl Write + Seek) -> Result<()> {
        self.write_with_context(writer, &RunContext::default())
    }

    pub(crate) fn write_with_context(
        &self,
        writer: impl Write + Seek,
        context: &RunContext,
    ) -> Result<()> {
        context.check()?;
        validate_history(&self.versions, &self.manifest)?;
        let manifest = serde_json::to_vec(&self.manifest).map_err(storage_error)?;
        let total = self.entries.bytes + (manifest.len() + self.source.len()) as u64;
        if total > MAX_PACKAGE_BYTES || manifest.len() as u64 > MAX_PACKAGE_RECORD_BYTES {
            return Err(AppError::invalid("oversized Ossia package"));
        }
        let mut zip = ZipWriter::new(writer);
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .last_modified_time(zip::DateTime::default());
        let mut done = 0_u32;
        let mut buffer = vec![0; BLOCK_BYTES];
        let mut entry = |name: &str, reader: &mut dyn Read| -> Result<()> {
            context.check()?;
            zip.start_file(name, options).map_err(storage_error)?;
            loop {
                context.check()?;
                let n = reader.read(&mut buffer).map_err(storage_error)?;
                if n == 0 {
                    break;
                }
                zip.write_all(&buffer[..n]).map_err(storage_error)?;
                done += n as u32;
                context.report_progress("packaging", Some((done, total as u32)));
            }
            Ok(())
        };
        entry("manifest.json", &mut manifest.as_slice())?;
        entry("score.ly", &mut self.source())?;
        for (name, path) in &self.entries.paths {
            entry(name, &mut File::open(path).map_err(storage_error)?)?;
        }
        context.check()?;
        if zip
            .finish()
            .map_err(storage_error)?
            .stream_position()
            .map_err(storage_error)?
            > MAX_PACKAGE_BYTES
        {
            return Err(AppError::invalid("oversized Ossia ZIP archive"));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../tests/snapshot/codec.rs"]
mod tests;
