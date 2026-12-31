//! Website activation is accepted only as a standalone OS argument or macOS Opened event.
mod receiver;

use crate::{Management, config, preferences, storage, window};
use clap::Parser;
use ossia_backend::score_package::{MAX_PACKAGE_BYTES, Package, valid_score};
use ossia_backend::{AppError, DocumentId, ErrorCode, Result, UiLanguage, cli, ipc, server};
use serde_json::json;
use std::{ffi::OsString, io::Write, path::Path, sync::Mutex};
use tauri::{Emitter, Manager, Url};

const MAX_BYTES: usize = 32 * 1024 * 1024;
const EXTENSION: &str = "ossia";

#[derive(Default)]
pub(crate) struct Bridge {
    selection: Mutex<Option<DocumentId>>,
    receiver: receiver::Receiver,
    upload: Mutex<Option<tempfile::NamedTempFile>>,
}

impl Bridge {
    pub(crate) fn take_selection(&self) -> Option<DocumentId> {
        self.selection.lock().unwrap().take()
    }
}

fn package_path(path: &Path) -> bool {
    path.is_absolute()
        && path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSION))
}

fn argument(mut args: impl Iterator<Item = OsString>) -> Option<String> {
    let first = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let path = Path::new(&first);
    if package_path(path) {
        return Url::from_file_path(path).ok().map(String::from);
    }
    let url = first.to_str()?;
    url.starts_with("ossia://").then(|| url.to_owned())
}

pub(super) fn launch_argument() -> Option<String> {
    argument(std::env::args_os().skip(1))
}

/// A deep link or an import package selects the GUI with its normal library.
pub fn desktop_arguments() -> cli::Args {
    if launch_argument().is_some() {
        cli::Args::parse_from(["ossia"])
    } else {
        cli::arguments()
    }
}

// Never replay an import or pass a private session token into an update installer.
pub(crate) fn relaunch_arguments() -> impl Iterator<Item = OsString> {
    std::env::args_os().skip(if launch_argument().is_some() { 2 } else { 1 })
}

async fn backend(app: &tauri::AppHandle) -> Result<String> {
    let state = app.state::<Management>();
    let config = config(&state)?;
    let _guard = state.runtime_lock.lock().await;
    if state.quit.stopping() {
        return Err(AppError::invalid("Ossia is stopping"));
    }
    let executable = std::env::current_exe().map_err(storage)?;
    let discovery = server::ensure_runtime_owned(&config, &executable, std::process::id()).await?;
    Ok(discovery.endpoint)
}

fn reveal(app: &tauri::AppHandle, document: DocumentId) -> Result<()> {
    *app.state::<Bridge>().selection.lock().unwrap() = Some(document);
    window::show(app)?;
    // The webview may still be starting. Its subscription also drains the pending selection.
    app.emit_to(window::LABEL, "website-score-ready", ())
        .map_err(storage)
}

async fn import(app: &tauri::AppHandle, endpoint: &str, package: Package) -> Result<()> {
    let result = ipc::call(endpoint, "website.import", package.into_request()).await?;
    reveal(
        app,
        serde_json::from_value(result["documentId"].clone()).map_err(storage)?,
    )
}

fn language(app: &tauri::AppHandle) -> UiLanguage {
    config(&app.state::<Management>())
        .and_then(|c| ossia_backend::preferences::load(&c.home))
        .map(|p| preferences::language(&p))
        .unwrap_or_else(|_| preferences::system_language())
}

// A digest inside a local file can detect corruption but cannot authenticate its author.
async fn confirm_source(lang: UiLanguage, slug: &str) -> bool {
    let (title, message) = match lang {
        UiLanguage::ZhCn => (
            "导入本地乐谱？",
            format!(
                "这份文件包含 LilyPond 源谱，编译时可能运行代码。请仅在信任文件来源时继续。\n\n乐谱标识：{slug}"
            ),
        ),
        UiLanguage::EnUs => (
            "Import local score?",
            format!(
                "This file contains LilyPond source that may run code during compilation. Continue only if you trust the file’s origin.\n\nScore ID: {slug}"
            ),
        ),
    };
    rfd::AsyncMessageDialog::new()
        .set_title(title)
        .set_description(message)
        .set_level(rfd::MessageLevel::Warning)
        .set_buttons(rfd::MessageButtons::OkCancel)
        .show()
        .await
        == rfd::MessageDialogResult::Ok
}

/// Drops carry file bytes only. Never grant the webview access to arbitrary paths.
#[tauri::command]
pub(crate) async fn management_drop_score(
    app: tauri::AppHandle,
    request: tauri::ipc::Request<'_>,
) -> Result<()> {
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err(AppError::invalid("expected a binary Ossia file"));
    };
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok())
            .ok_or_else(|| AppError::invalid("invalid upload header"))
    };
    let offset = header("x-ossia-offset")?;
    let total = header("x-ossia-total")?;
    let file = {
        let bridge = app.state::<Bridge>();
        let mut slot = bridge.upload.lock().map_err(storage)?;
        let mut file = if offset == 0 {
            tempfile::Builder::new()
                .suffix(".ossia")
                .tempfile()
                .map_err(storage)?
        } else {
            slot.take()
                .ok_or_else(|| AppError::invalid("missing upload"))?
        };
        if total > MAX_PACKAGE_BYTES
            || offset >= total
            || bytes.is_empty()
            || bytes.len() > 1024 * 1024
            || bytes.len() as u64 > total - offset
            || file.as_file().metadata().map_err(storage)?.len() != offset
        {
            return Err(AppError::invalid("invalid score package chunk"));
        }
        file.write_all(bytes).map_err(storage)?;
        if offset + (bytes.len() as u64) < total {
            *slot = Some(file);
            return Ok(());
        }
        file
    };
    import_local(&app, file.path()).await
}

async fn import_local(app: &tauri::AppHandle, path: &Path) -> Result<()> {
    let endpoint = backend(app).await?;
    let mut result = ipc::call(&endpoint, "score-package.open", json!({"path":path})).await?;
    if let Some(label) = result["slug"].as_str() {
        if !confirm_source(language(app), label).await {
            return Ok(());
        }
        result = ipc::call(
            &endpoint,
            "score-package.open",
            json!({"path":path,"confirm":result["digest"]}),
        )
        .await?;
    }
    reveal(
        app,
        serde_json::from_value(result["documentId"].clone()).map_err(storage)?,
    )
}

async fn handle(app: &tauri::AppHandle, url: Url) -> Result<()> {
    if url.scheme() == "file" {
        if url.host_str().is_some() || url.query().is_some() || url.fragment().is_some() {
            return Err(AppError::invalid("expected a local import file"));
        }
        let path = url
            .to_file_path()
            .map_err(|_| AppError::invalid("invalid import path"))?;
        return import_local(app, &path).await;
    }
    let link = receiver::Link::parse(url)?;
    let endpoint = backend(app).await?;
    let bridge = app.state::<Bridge>();
    match bridge.receiver.receive(link).await? {
        Some((package, reply)) => {
            let result = import(app, &endpoint, package).await;
            let _ = reply.send(result.is_ok());
            result
        }
        None => Ok(()),
    }
}

fn guidance(error: &AppError, language: UiLanguage, file: bool) -> &'static str {
    let reason = error.detail.as_ref().and_then(|d| d["reason"].as_str());
    let (zh, en) = match error.code {
        _ if file && reason == Some("packageTooNew") => (
            "此 .ossia 文件使用了较新的格式。请更新 Ossia 后重新打开文件。",
            "This .ossia file uses a newer format. Update Ossia and reopen the file.",
        ),
        _ if file && reason == Some("packageTooOld") => (
            "当前版本的 Ossia 已不支持此 .ossia 文件的旧格式。请使用支持该格式的旧版 Ossia 打开并重新导出。",
            "This .ossia format is no longer supported. Open the file in a compatible older version of Ossia and export it again.",
        ),
        _ if file && reason == Some("packageInvalid") => (
            "无法读取此 .ossia 文件。文件可能已损坏或格式不正确。请重新导出或下载文件。",
            "This .ossia file may be damaged or in the wrong format. Export or download it again.",
        ),
        ErrorCode::RuntimeIncompatible | ErrorCode::UnsupportedSource => (
            "请退出 Ossia，安装或更新至最新版后重试。",
            "Quit Ossia, install or update to the latest version, then try again.",
        ),
        ErrorCode::Conflict | ErrorCode::InvalidInput | ErrorCode::InvalidRequest if file => (
            "请检查 .ossia 文件是否完整。必要时，请重新导出或下载文件后再试。",
            "Check that the .ossia file is complete, or export or download it again.",
        ),
        ErrorCode::Conflict | ErrorCode::InvalidInput | ErrorCode::InvalidRequest => (
            "请刷新官网乐谱页后重试，或重新下载乐谱文件包。",
            "Reload the score page and try again, or download a new score package.",
        ),
        ErrorCode::Forbidden => (
            "这份乐谱暂不支持导入。",
            "This score is unavailable for import.",
        ),
        ErrorCode::CompileFailed => (
            "乐谱编译失败。请更新至最新版 Ossia 后重试。",
            "The score could not be compiled. Update Ossia and try again.",
        ),
        _ if file => (
            "请检查本地乐谱库和文件是否可用，然后重新打开 .ossia 文件。",
            "Check the local library and reopen the .ossia file.",
        ),
        _ => (
            "请在官网乐谱页重试，或下载乐谱文件包后用 Ossia 打开。",
            "Try again on the score page, or download the score package and open it with Ossia.",
        ),
    };
    match language {
        UiLanguage::ZhCn => zh,
        UiLanguage::EnUs => en,
    }
}

pub(super) fn open(app: &tauri::AppHandle, raw: &str) {
    let Ok(url) = Url::parse(raw) else { return };
    if !matches!(url.scheme(), "ossia" | "file") {
        return;
    }
    let file = url.scheme() == "file";
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = handle(&app, url).await {
            let lang = language(&app);
            let title = match lang {
                UiLanguage::ZhCn => "无法导入乐谱",
                UiLanguage::EnUs => "Could not import score",
            };
            let message = format!("{}\n\n{}", guidance(&error, lang, file), error.message);
            let _ = window::show(&app);
            rfd::AsyncMessageDialog::new()
                .set_title(title)
                .set_description(message)
                .set_level(rfd::MessageLevel::Error)
                .show()
                .await;
        }
    });
}

#[cfg(test)]
#[path = "../../tests/website/mod.rs"]
mod tests;
