//! Finds, downloads and installs new versions of the app from its GitHub releases. The only network code.
//!
//! Every package must be signed with the key whose public half is in `tauri.conf.json`, and for the version
//! that it claims to be. Without that key this module does nothing.

use crate::engine::Engine;
use crate::error::{AppError, Result};
use serde::Serialize;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tauri::ipc::Channel;
use tauri::{AppHandle, State};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

const CHECK_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Serialize)]
pub struct Release {
    version: String,
    /// Markdown.
    notes: String,
}

struct Found {
    update: Update,
    /// Only once it was downloaded and its signature is good.
    package: Option<Vec<u8>>,
}

/// The version that was found.
#[derive(Default)]
pub struct Pending(Mutex<Option<Found>>);

impl Pending {
    fn lock(&self) -> MutexGuard<'_, Option<Found>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Only a packaged app with a key can replace itself.
fn available(app: &AppHandle) -> bool {
    let key = app.config().plugins.0.get("updater").and_then(|updater| updater["pubkey"].as_str());
    key.is_some_and(|key| !key.is_empty()) && crate::own_app().is_some()
}

fn failed(error: Error) -> AppError {
    let code = match error {
        Error::Reqwest(_) | Error::Network(_) | Error::ReleaseNotFound => "update_network",
        Error::Minisign(_) | Error::Base64(_) | Error::SignedVersionMismatch { .. } | Error::MissingSignedVersion => {
            "update_signature"
        }
        _ => "update",
    };
    AppError::new(code, error.to_string())
}

/// The newest release, or `None` if this is the newest or there is none for this processor.
#[tauri::command]
pub async fn check_update(app: AppHandle, pending: State<'_, Pending>) -> Result<Option<Release>> {
    if !available(&app) {
        return Err(AppError::new("update_off", ""));
    }
    let updater = app.updater_builder().timeout(CHECK_TIMEOUT).build().map_err(failed)?;
    let mut update = match updater.check().await {
        Ok(update) => update,
        Err(Error::TargetNotFound(_) | Error::TargetsNotFound(_)) => None,
        Err(error) => return Err(failed(error)),
    };
    if let Some(update) = &mut update {
        // The limit is for the question, not for a download over a slow connection.
        update.timeout = None;
    }
    let release =
        update.as_ref().map(|one| Release { version: one.version.clone(), notes: one.body.clone().unwrap_or_default() });
    let mut pending = pending.lock();
    let same = |found: &Found| {
        update.as_ref().is_some_and(|one| one.version == found.update.version && one.signature == found.update.signature)
    };
    // The same one, already downloaded, is still good.
    if !pending.as_ref().is_some_and(|found| found.package.is_some() && same(found)) {
        *pending = update.map(|update| Found { update, package: None });
    }
    Ok(release)
}

/// Downloads the version that was found, unless it is already here, and checks its signature. Tells the percentage.
#[tauri::command]
pub async fn download_update(pending: State<'_, Pending>, progress: Channel<u8>) -> Result<()> {
    let update = match &*pending.lock() {
        Some(Found { package: Some(_), .. }) => return Ok(()),
        Some(found) => found.update.clone(),
        None => return Err(AppError::new("update", "")),
    };
    let (mut done, mut last) = (0u64, 0u8);
    let on_part = |size: usize, total: Option<u64>| {
        done += size as u64;
        let percent = total.filter(|total| *total > 0).map_or(0, |total| (done * 100 / total).min(100) as u8);
        if percent != last {
            last = percent;
            let _ = progress.send(percent);
        }
    };
    let package = update.download(on_part, || {}).await.map_err(failed)?;
    // Another search could have found a different one meanwhile.
    if let Some(found) = pending.lock().as_mut().filter(|found| found.update.signature == update.signature) {
        found.package = Some(package);
    }
    Ok(())
}

/// Replaces the app and opens the new one. Refused with `busy` while something is running.
#[tauri::command]
pub async fn install_update(app: AppHandle, engine: State<'_, Arc<Engine>>, pending: State<'_, Pending>) -> Result<()> {
    let (update, package) = match &*pending.lock() {
        Some(Found { update, package: Some(package) }) => (update.clone(), package.clone()),
        _ => return Err(AppError::new("update", "")),
    };
    let engine = Arc::clone(&engine);
    let install = move || engine.replace_app(|| update.install(package).map_err(failed));
    tauri::async_runtime::spawn_blocking(install).await.map_err(|e| AppError::new("update", e.to_string()))??;
    app.request_restart();
    Ok(())
}
