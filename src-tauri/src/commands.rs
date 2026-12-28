//! What the interface can ask for. Each command validates and calls the engine.

use crate::backup::Report;
use crate::destination::DestinationView;
use crate::engine::{Engine, Snapshot};
use crate::error::{AppError, Result};
use crate::macos;
use crate::menu;
use crate::sections::Id;
use crate::settings::Preferences;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

type Shared<'a> = State<'a, Arc<Engine>>;

#[tauri::command(async)]
pub fn load(engine: Shared) -> Result<Snapshot> {
    engine.snapshot()
}

#[tauri::command(async)]
pub fn reset_settings(engine: Shared) -> Result<Snapshot> {
    engine.reset_settings()
}

#[tauri::command(async)]
pub fn save_settings(app: AppHandle, engine: Shared, settings: Preferences) -> Result<Snapshot> {
    let language = settings.language;
    let changed = engine.settings()?.preferences.language != language;
    let snapshot = engine.save_preferences(settings)?;
    if changed {
        let _ = menu::set(&app, language);
    }
    Ok(snapshot)
}

#[tauri::command(async)]
pub fn has_full_access(engine: Shared) -> bool {
    engine.place.has_full_access()
}

/// The sizes arrive one by one, as `measured` events.
#[tauri::command(async)]
pub fn measure(app: AppHandle, engine: Shared) {
    engine.measure(&|measured| {
        let _ = app.emit("measured", measured);
    });
}

#[tauri::command(async)]
pub fn destination(engine: Shared) -> Result<Option<DestinationView>> {
    engine.destination()
}

/// Asks for a folder. `None` if the user closed the dialog.
#[tauri::command(async)]
pub fn choose_destination(app: AppHandle, engine: Shared) -> Result<Option<DestinationView>> {
    let Some(folder) = app.dialog().file().blocking_pick_folder() else { return Ok(None) };
    let folder = folder.into_path().map_err(|e| AppError::new("io", e.to_string()))?;
    engine.choose_destination(&folder)
}

/// macOS asks for the password of the NAS if it does not have it.
#[tauri::command(async)]
pub fn connect_destination(app: AppHandle, engine: Shared) -> Result<()> {
    let Some(address) = engine.address()? else { return Ok(()) };
    app.opener().open_url(address, None::<&str>).map_err(|e| AppError::new("io", e.to_string()))
}

#[tauri::command(async)]
pub fn is_brave_open(engine: Shared) -> bool {
    engine.is_brave_open()
}

#[tauri::command(async)]
pub fn quit_brave(engine: Shared) {
    if engine.place.fictional {
        let _ = std::fs::remove_file(engine.place.home.join(crate::DEMO_BRAVE));
    } else {
        macos::quit_brave();
    }
}

#[tauri::command(async)]
pub fn back_up(app: AppHandle, engine: Shared, ids: Vec<Id>) -> Result<Report> {
    engine.back_up(&ids, &mut |progress| {
        let _ = app.emit("progress", progress);
    })
}

#[tauri::command]
pub fn stop(engine: Shared) {
    engine.stop();
}

#[tauri::command(async)]
pub fn open_backup(app: AppHandle, engine: Shared) -> Result<()> {
    let Some(folder) = engine.last_folder() else { return Ok(()) };
    app.opener().open_path(folder.to_string_lossy(), None::<&str>).map_err(|e| AppError::new("io", e.to_string()))
}

#[tauri::command(async)]
pub fn quit(app: AppHandle, engine: Shared) {
    engine.stop_and_wait(Duration::from_secs(10));
    app.exit(0);
}

/// Only these pages, by name.
#[tauri::command]
pub fn open_page(app: AppHandle, page: String) -> Result<()> {
    let url = match page.as_str() {
        "project" => "https://github.com/VlV-515/backup-vlv",
        "sourceforge" => "https://sourceforge.net/projects/backup-vlv/",
        "author" => "https://github.com/VlV-515",
        "license" => "https://github.com/VlV-515/backup-vlv/blob/main/LICENSE",
        "disk_access" => "x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles",
        _ => return Ok(()),
    };
    app.opener().open_url(url, None::<&str>).map_err(|e| AppError::new("io", e.to_string()))
}
