//! Stable CLI entry published in the selected data directory.
use crate::record::storage;
use ossia_types::{normalize_path, path_text, AppError, ContentHash, ErrorCode};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

/// Path agents can use without depending on PATH or the application location.
pub fn cli_path(home: &Path) -> PathBuf {
    home.join(if cfg!(windows) { "ossia.exe" } else { "ossia" })
}

/// Publish or refresh the CLI entry without replacing a foreign regular file.
pub fn publish(home: &Path, executable: &Path) -> Result<(), AppError> {
    let executable = executable.canonicalize().map_err(storage)?;
    fs::create_dir_all(home).map_err(storage)?;
    #[cfg(unix)]
    {
        let entry = cli_path(home);
        if fs::read_link(&entry).ok().as_ref() == Some(&executable) {
            return Ok(());
        }
        match fs::symlink_metadata(&entry) {
            Ok(meta) if !meta.file_type().is_symlink() => return Err(foreign(&entry)),
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(storage(error)),
        }
        let staged = tempfile::tempdir_in(home).map_err(storage)?;
        let link = staged.path().join("ossia");
        std::os::unix::fs::symlink(executable, &link).map_err(storage)?;
        fs::rename(link, entry).map_err(storage)?;
    }
    #[cfg(windows)]
    publish_copy(&home.canonicalize().map_err(storage)?, &executable)?;

    Ok(())
}

#[derive(Serialize, Deserialize)]
struct Origin {
    source: PathBuf,
    sha256: ContentHash,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    runtime: BTreeMap<String, ContentHash>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    replacing: Option<ContentHash>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    replacing_runtime: BTreeMap<String, ContentHash>,
}

/// Resolve bundled resources relative to the original app when running a CLI copy.
pub fn resource_executable(executable: &Path) -> Result<PathBuf, AppError> {
    let parent = executable
        .parent()
        .ok_or_else(|| storage("executable has no parent"))?;
    if executable.file_name() != cli_path(parent).file_name() {
        return Ok(executable.into());
    }
    let origin = match fs::read(parent.join("cli-origin.json")) {
        Ok(bytes) => serde_json::from_slice::<Origin>(&bytes).map_err(storage)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(executable.into()),
        Err(error) => return Err(storage(error)),
    };
    if ContentHash::of(&fs::read(executable).map_err(storage)?) != origin.sha256 {
        return Err(foreign(executable));
    }
    if !origin.source.is_absolute() {
        return Err(storage("CLI origin must be an absolute executable path"));
    }
    Ok(origin.source)
}

#[cfg(any(windows, test))]
fn publish_copy(home: &Path, executable: &Path) -> Result<(), AppError> {
    let entry = cli_path(home);
    if entry == executable {
        return Ok(());
    }
    use crate::transaction::{File, FileTransaction};

    // Starting the CLI must not wait for unrelated Agent discovery.
    let _lock = crate::record::lock_file(&home.join(".cli-publish.lock"))?;
    let mut origin = File::read(home.join("cli-origin.json"))?;
    if origin.link.is_some() {
        return Err(foreign(&origin.path));
    }
    let previous: Option<Origin> = origin
        .before
        .as_deref()
        .map(serde_json::from_slice)
        .transpose()
        .map_err(storage)?;

    let sha256 = ContentHash::of(&fs::read(executable).map_err(storage)?);
    let existing = match fs::symlink_metadata(&entry) {
        Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => {
            let hash = ContentHash::of(&fs::read(&entry).map_err(storage)?);
            let managed = previous
                .as_ref()
                .is_some_and(|p| p.sha256 == hash || p.replacing.as_ref() == Some(&hash));
            if hash != sha256 && !managed {
                return Err(foreign(&entry));
            }
            Some(hash)
        }
        Ok(_) => return Err(foreign(&entry)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(storage(error)),
    };
    // Never rewrite a running, unchanged executable. Still repair missing DLLs.
    let staged = if existing.as_ref() == Some(&sha256) {
        None
    } else {
        let file = tempfile::NamedTempFile::new_in(home).map_err(storage)?;
        fs::copy(executable, file.path()).map_err(storage)?;
        if ContentHash::of(&fs::read(file.path()).map_err(storage)?) != sha256 {
            return Err(storage("Ossia executable changed while publishing its CLI"));
        }
        Some(file)
    };

    let mut files = Vec::new();
    let mut runtime = BTreeMap::new();
    let mut replacing_runtime = BTreeMap::new();
    // The loader needs the CRT before the CLI can read its resource origin.
    for name in include_str!("../resources/windows-crt.txt").lines() {
        let old = previous.as_ref().and_then(|p| p.runtime.get(name));
        let source = executable.with_file_name(name);
        let bundled = source.try_exists().map_err(storage)?;
        if !bundled && old.is_none() {
            continue;
        }
        let mut dll = File::read(home.join(name))?;
        if dll.link.is_some() {
            return Err(foreign(&dll.path));
        }
        let existing = dll.before.as_deref().map(ContentHash::of);
        let managed = existing.as_ref().is_some_and(|hash| {
            Some(hash) == old
                || previous
                    .as_ref()
                    .and_then(|p| p.replacing_runtime.get(name))
                    == Some(hash)
        });
        if !bundled {
            // A development build without app-local libraries must not disown
            // an unchanged runtime installed by an earlier packaged build.
            if let Some(hash) = existing.filter(|_| managed) {
                runtime.insert(name.to_owned(), hash);
            }
            continue;
        }
        let bytes = fs::read(&source).map_err(storage)?;
        if existing.is_some() && !managed {
            if dll.before.as_ref() == Some(&bytes) {
                continue; // Reuse an identical foreign DLL without adopting it.
            }
            return Err(foreign(&dll.path));
        }
        let hash = ContentHash::of(&bytes);
        if let Some(old) = existing.filter(|old| *old != hash) {
            replacing_runtime.insert(name.to_owned(), old);
        }
        runtime.insert(name.to_owned(), hash);
        dll.after = Some(bytes);
        files.push(dll);
    }
    // Write the new hashes before touching the DLLs or EXE. A restart can
    // then resume a partial update, accepting only the exact old or new files.
    let mut record = Origin {
        source: executable.into(),
        replacing: existing.clone().filter(|hash| hash != &sha256),
        sha256,
        runtime,
        replacing_runtime,
    };
    origin.after = Some(serde_json::to_vec(&record).map_err(storage)?);
    let completed = if record.replacing.is_some() || !record.replacing_runtime.is_empty() {
        record.replacing = None;
        record.replacing_runtime.clear();
        Some(File {
            path: origin.path.clone(),
            link: None,
            before: origin.after.clone(),
            after: Some(serde_json::to_vec(&record).map_err(storage)?),
        })
    } else {
        None
    };
    // Roll back the small files if Windows refuses to replace a busy EXE.
    let changes = FileTransaction::default();
    changes.apply(std::iter::once(origin).chain(files))?;
    if let Some(file) = staged {
        let result = if existing.is_none() {
            file.persist_noclobber(&entry)
        } else {
            file.persist(&entry)
        };
        changes.finish(result.map(|_| ()).map_err(|e| storage(e.error)))?;
    }
    changes.apply(completed)
}

fn foreign(entry: &Path) -> AppError {
    AppError::new(
        ErrorCode::Conflict,
        format!("CLI entry is not managed by Ossia: {}", entry.display()),
    )
}

pub(crate) fn guide_command(home: &Path, env: &BTreeMap<String, String>) -> String {
    let mut args = vec![path_text(cli_path(home)), "--home".into(), path_text(home)];
    for (key, flag) in [
        ("OSSIA_ENGINE_ROOT", "--engine-root"),
        ("OSSIA_STATIC_DIR", "--static-dir"),
        ("OSSIA_DOCS_ROOT", "--docs-root"),
    ] {
        if let Some(value) = env.get(key) {
            args.extend([flag.into(), normalize_path(value)]);
        }
    }
    args.push("guide".into());
    let command = args
        .iter()
        .map(|arg| {
            if cfg!(windows) {
                format!("'{}'", arg.replace('\'', "''"))
            } else {
                format!("'{}'", arg.replace('\'', "'\\''"))
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    if cfg!(windows) {
        format!("& {command}")
    } else {
        command
    }
}

#[cfg(test)]
#[path = "../tests/launcher.rs"]
mod tests;
