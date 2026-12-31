use super::*;
use std::io::Cursor;

fn basic() -> ScorePackage {
    ScorePackage::basic(
        "雪\r\n".as_bytes().to_vec(),
        "标题".into(),
        "Title".into(),
        BTreeMap::new(),
    )
    .unwrap()
}

#[test]
fn minimal_is_deterministic_and_preserves_exact_utf8() {
    let package = basic();
    let mut first = Cursor::new(Vec::new());
    let mut second = Cursor::new(Vec::new());
    package.write(&mut first).unwrap();
    package.write(&mut second).unwrap();
    assert_eq!(first, second);
    let decoded = ScorePackage::read(first).unwrap();
    assert_eq!(decoded.source(), package.source());
    assert_eq!(decoded.title(true), "标题");
    assert_eq!(decoded.title(false), "Title");
    assert!(decoded.is_basic());
    let mut zip = ZipArchive::new(second).unwrap();
    assert_eq!(zip.len(), 2);
    let mut text = String::new();
    zip.by_name("manifest.json")
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&text).unwrap(),
        serde_json::json!({
            "version":2,"title":{"zh":"标题","en":"Title"},"instruments":{},"sourceHash":package.source_hash()
        })
    );
}

#[test]
fn rejects_invalid_digests_paths_undeclared_files_and_ambiguous_archives() {
    for name in [
        "../evil",
        "history/versions.json",
        "drawing.json",
        "original/input.pdf",
        "annotations.json",
    ] {
        let mut package = basic();
        package.entries.add(name.into(), b"[]").unwrap();
        let mut file = Cursor::new(Vec::new());
        package.write(&mut file).unwrap();
        assert!(ScorePackage::read(file).is_err(), "{name}");
    }
    let mut package = basic();
    package.source = b"modified".to_vec();
    let mut file = Cursor::new(Vec::new());
    package.write(&mut file).unwrap();
    assert!(ScorePackage::read(file).is_err());
    let mut file = Cursor::new(Vec::new());
    basic().write(&mut file).unwrap();
    file.write_all(b"trailer").unwrap();
    assert!(ScorePackage::read(file).is_err());
}

#[test]
fn duplicate_history_sequence_is_rejected_on_write_and_read() {
    let mut package = basic();
    package.manifest.history = true;
    let revision = serde_json::json!({"seq":1,"origin":"import","author":"a","summary":"s","createdAt":"now","sourceHash":package.source_hash()});
    let body = serde_json::to_vec(&[&revision, &revision]).unwrap();
    package.versions = decode(&body).unwrap();
    let mut file = Cursor::new(Vec::new());
    assert!(package.write(&mut file).is_err());

    let mut zip = ZipWriter::new(&mut file);
    for (name, bytes) in [
        (
            "manifest.json",
            serde_json::to_vec(&package.manifest).unwrap(),
        ),
        ("score.ly", package.source().to_vec()),
        ("history/versions.json", body),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(&bytes).unwrap();
    }
    zip.finish().unwrap();
    assert!(ScorePackage::read(file).is_err());
}

#[test]
fn repeated_sources_cannot_bypass_history_count_limit() {
    let mut package = basic();
    package.manifest.history = true;
    for seq in 1..=MAX_ENTRIES + 1 {
        package.versions.push(Revision {
            seq: seq as u64,
            source_hash: package.source_hash().clone(),
            origin: VersionOrigin::Import,
            author: "Ossia".into(),
            summary: "Repeated content".into(),
            created_at: "now".into(),
        });
    }
    let mut file = Cursor::new(Vec::new());
    assert!(package.write(&mut file).is_err());
    assert!(file.get_ref().is_empty());
    package.versions.pop();
    package
        .entries
        .add(
            "history/versions.json".into(),
            &serde_json::to_vec(&package.versions).unwrap(),
        )
        .unwrap();
    package.write(&mut file).unwrap();
    assert_eq!(
        ScorePackage::read(file).unwrap().versions.len(),
        MAX_ENTRIES
    );
}

// Trigger cancellation from I/O itself so the test does not depend on worker timing.
#[derive(Default)]
struct Interrupt {
    inner: Cursor<Vec<u8>>,
    context: RunContext,
    transferred: usize,
}

impl Interrupt {
    fn count(&mut self, n: usize) -> usize {
        self.transferred += n;
        if self.transferred >= 256 * 1024 {
            self.context.cancellation.cancel();
        }
        n
    }
}

impl Read for Interrupt {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        Ok(self.count(n))
    }
}

impl Write for Interrupt {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = self.inner.write(buf)?;
        Ok(self.count(n))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

impl Seek for Interrupt {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.inner.seek(pos)
    }
}

#[test]
fn cancellation_interrupts_large_entries_in_both_directions() {
    let mut state = 1_u32;
    let source: Vec<u8> = (0..2 * 1024 * 1024)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            b' ' + ((state >> 24) % 95) as u8
        })
        .collect();
    let package =
        ScorePackage::basic(source, "中文".into(), "English".into(), BTreeMap::new()).unwrap();
    let mut output = Interrupt::default();
    let context = output.context.clone();
    assert_eq!(
        package
            .write_with_context(&mut output, &context)
            .unwrap_err()
            .code,
        ErrorCode::Cancelled
    );
    let progress = context.progress().unwrap();
    assert_eq!(progress.phase, "packaging");
    assert!(progress.completed.unwrap() < progress.total.unwrap());

    let mut input = Interrupt::default();
    package.write(&mut input.inner).unwrap();
    let context = input.context.clone();
    assert_eq!(
        ScorePackage::read_with_context(&mut input, &context)
            .err()
            .unwrap()
            .code,
        ErrorCode::Cancelled
    );
    assert!(input.transferred < input.inner.get_ref().len());
}

#[test]
fn public_manifest_limit_applies_to_expanded_bytes() {
    let score = basic();
    for extra in [0, 1] {
        let mut manifest = serde_json::to_vec(&score.manifest).unwrap();
        manifest.resize(MAX_WEBSITE_MANIFEST_BYTES as usize + extra, b' ');
        let mut file = Cursor::new(Vec::new());
        let mut zip = ZipWriter::new(&mut file);
        for (name, bytes) in [
            ("manifest.json", manifest.as_slice()),
            ("score.ly", score.source()),
        ] {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
        assert!(ScorePackage::read(&mut file).is_ok());
        assert_eq!(ScorePackage::read_website(file).is_ok(), extra == 0);
    }
}

#[test]
#[ignore = "stages 2 GiB of history on disk"]
fn expanded_package_at_the_exact_byte_limit_round_trips() {
    let mut package = basic();
    package.manifest.history = true;
    let mut source = vec![b' '; MAX_PACKAGE_SOURCE_BYTES as usize];
    // Use distinct, compressible source comments to exercise the expanded-size
    // limit without retaining the entire history in memory.
    for seq in 1..=MAX_PACKAGE_BYTES / MAX_PACKAGE_SOURCE_BYTES {
        source[..4].copy_from_slice(format!("%{seq:03}").as_bytes());
        let hash = ContentHash::of(&source);
        package.versions.push(Revision {
            seq,
            source_hash: hash,
            origin: VersionOrigin::Import,
            author: "test".into(),
            summary: String::new(),
            created_at: "now".into(),
        });
        let remaining = MAX_PACKAGE_BYTES - package.entries.bytes;
        if remaining == MAX_PACKAGE_SOURCE_BYTES {
            let overhead = serde_json::to_vec(&package.manifest).unwrap().len()
                + package.source().len()
                + serde_json::to_vec(&package.versions).unwrap().len();
            source.truncate(source.len() - overhead);
            package.versions.last_mut().unwrap().source_hash = ContentHash::of(&source);
        }
        package
            .entries
            .add(
                source_path(&package.versions.last().unwrap().source_hash),
                &source,
            )
            .unwrap();
    }
    package
        .entries
        .add(
            "history/versions.json".into(),
            &serde_json::to_vec(&package.versions).unwrap(),
        )
        .unwrap();
    let mut file = tempfile::tempfile().unwrap();
    package.manifest.title.en.push('x');
    assert!(package.write(&mut file).is_err());
    package.manifest.title.en.pop();
    package.write(&mut file).unwrap();
    drop(package);
    let restored = ScorePackage::read(file).unwrap();
    assert_eq!(
        restored.entries.bytes
            + restored.source().len() as u64
            + serde_json::to_vec(&restored.manifest).unwrap().len() as u64,
        MAX_PACKAGE_BYTES
    );
}

#[test]
fn package_version_direction_precedes_manifest_schema_validation() {
    for (version, reason) in [
        (1, "packageTooOld"),
        (3, "packageTooNew"),
        (u32::MAX, "packageTooNew"),
    ] {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("manifest.json", SimpleFileOptions::default())
            .unwrap();
        write!(
            zip,
            "{}",
            serde_json::json!({"version":version,"otherSchema":true})
        )
        .unwrap();
        let error = ScorePackage::read(zip.finish().unwrap()).err().unwrap();
        assert_eq!(error.code, ErrorCode::UnsupportedSource);
        assert_eq!(
            error.detail,
            Some(serde_json::json!({"reason":reason,"version":version,"supportedVersion":2}))
        );
    }
}
