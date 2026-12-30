//! Stable CLI entry published in the selected data directory.
use crate::record::storage;
use ossia_types::{AppError, ContentHash, ErrorCode, normalize_path, path_text};
use serde::Deserialize;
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
    publish_launcher(
        home,
        &executable,
        include_bytes!(concat!(env!("OUT_DIR"), "/ossia-cli.exe")),
    )?;

    Ok(())
}

// Older Windows releases published a copy of the application itself.
#[derive(Deserialize)]
struct Origin {
    source: PathBuf,
    sha256: ContentHash,
}

fn legacy_origin(home: &Path) -> Result<Option<Origin>, AppError> {
    match fs::read(home.join("cli-origin.json")) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(storage),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(storage(error)),
    }
}

/// Resolve bundled resources for legacy CLI copies. Launchers run the original
/// executable directly, so its own directory already contains the resources.
pub fn resource_executable(executable: &Path) -> Result<PathBuf, AppError> {
    let parent = executable
        .parent()
        .ok_or_else(|| storage("executable has no parent"))?;
    if executable.file_name() != cli_path(parent).file_name() {
        return Ok(executable.into());
    }
    let Some(origin) = legacy_origin(parent)? else {
        return Ok(executable.into());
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
fn publish_launcher(home: &Path, executable: &Path, launcher: &[u8]) -> Result<(), AppError> {
    use crate::record::{atomic_write, lock_file};
    let entry = cli_path(home);
    if home
        .canonicalize()
        .map_err(storage)?
        .join(entry.file_name().unwrap())
        == executable
    {
        return Ok(());
    }
    let _lock = lock_file(&home.join(".cli-publish.lock"))?;
    let record = home.join("cli-launcher.txt");
    let source = executable
        .to_str()
        .filter(|s| !s.contains(['\n', '\r']))
        .ok_or_else(|| storage("invalid CLI target"))?;
    let digest = ContentHash::of(launcher);
    let current = match fs::symlink_metadata(&entry) {
        Ok(meta) if meta.is_file() => Some(ContentHash::of(&fs::read(&entry).map_err(storage)?)),
        Ok(_) => return Err(foreign(&entry)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(storage(e)),
    };
    let previous = match fs::symlink_metadata(&record) {
        Ok(meta) if meta.is_file() => Some(fs::read_to_string(&record).map_err(storage)?),
        Ok(_) => return Err(foreign(&record)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(storage(e)),
    };
    if let Some(text) = &previous {
        let mut lines = text.lines();
        let path = Path::new(lines.next().unwrap_or_default());
        let hashes: Vec<_> = lines.collect();
        if !path.is_absolute()
            || !(1..=2).contains(&hashes.len())
            || hashes
                .iter()
                .any(|h| ContentHash::try_from(h.to_string()).is_err())
            || current
                .as_ref()
                .is_some_and(|h| !hashes.contains(&h.as_str()) && h != &digest)
        {
            return Err(foreign(&record));
        }
    } else if let Some(hash) = &current
        && hash != &digest
        && legacy_origin(home)?.is_none_or(|origin| origin.sha256 != *hash)
    {
        return Err(foreign(&entry));
    }

    let ready = format!("{source}\n{}\n", digest.as_str());
    if current.as_ref() == Some(&digest) {
        if previous.as_deref() != Some(&ready) {
            atomic_write(&record, ready.as_bytes())?;
        }
        return Ok(());
    }
    // Install the target first. A running old launcher can use the new path,
    // and a retry accepts only the two known hashes across the atomic rename.
    if let Some(old) = &current {
        atomic_write(&record, format!("{ready}{}\n", old.as_str()).as_bytes())?;
    } else {
        atomic_write(&record, ready.as_bytes())?;
    }
    if let Err(error) = atomic_write(&entry, launcher) {
        // Windows can lock the launcher that started this backend. Retarget
        // that known launcher now and retry its replacement on the next run.
        // Never defer migration of a legacy application copy.
        if cfg!(windows)
            && let Some(old) = &current
            && previous.as_deref().and_then(|s| s.lines().nth(1)) == Some(old.as_str())
            && fs::OpenOptions::new()
                .write(true)
                .open(&entry)
                .is_err_and(|e| matches!(e.raw_os_error(), Some(5 | 32)))
            && ContentHash::of(&fs::read(&entry).map_err(storage)?) == *old
        {
            return atomic_write(&record, format!("{source}\n{}\n", old.as_str()).as_bytes());
        }
        return Err(error);
    }
    if current.is_some() {
        atomic_write(&record, ready.as_bytes())?;
    }
    Ok(())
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
