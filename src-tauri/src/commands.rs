//! What the interface can ask for. Each command validates and calls the engine.

use crate::backup::Open;
use crate::destination::DestinationView;
use crate::engine::{Cleaned, Engine, Snapshot};
use crate::error::{AppError, Result};
use crate::files::Page;
use crate::history::Event;
use crate::library::BackupView;
use crate::macos::{self, Program};
use crate::menu;
use crate::progress::Report;
use crate::restore::{Existing, Mode};
use crate::sections::Id;
use crate::settings::Preferences;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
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
    let Some(folder) = pick(&app)? else { return Ok(None) };
    engine.choose_destination(&folder)
}

fn pick(app: &AppHandle) -> Result<Option<PathBuf>> {
    let folder = app.dialog().file().blocking_pick_folder();
    folder.map(|folder| folder.into_path().map_err(|e| AppError::new("io", e.to_string()))).transpose()
}

#[tauri::command(async)]
pub fn backups(engine: Shared) -> Result<Vec<BackupView>> {
    engine.backups()
}

/// Asks for a folder with backups. `None` if the user closed the dialog.
#[tauri::command(async)]
pub fn look_elsewhere(app: AppHandle, engine: Shared) -> Result<Option<Vec<BackupView>>> {
    pick(&app)?.map(|folder| engine.look_in(&folder)).transpose()
}

/// How much was read arrives as `reading` events.
#[tauri::command(async)]
pub fn read_backup(app: AppHandle, engine: Shared, id: String) -> Result<BackupView> {
    engine.read_backup(&id, &mut reading(&app))
}

fn reading(app: &AppHandle) -> impl FnMut(f64) {
    let mut last = Instant::now();
    move |part| {
        if last.elapsed() > Duration::from_millis(150) {
            last = Instant::now();
            let _ = app.emit("reading", part);
        }
    }
}

/// How much was read arrives as `reading` events.
#[tauri::command(async)]
pub fn open_files(app: AppHandle, engine: Shared, id: String, section: Id) -> Result<Page> {
    engine.open_files(&id, section, &mut reading(&app))
}

/// What a folder of that list has, or what has these words in its name.
#[tauri::command(async)]
pub fn browse(engine: Shared, folder: Option<usize>, words: String) -> Result<Page> {
    engine.browse(folder, &words)
}

#[tauri::command(async)]
pub fn close_files(engine: Shared) {
    engine.close_files();
}

#[tauri::command(async)]
pub fn history(engine: Shared) -> Vec<Event> {
    engine.history()
}

#[tauri::command(async)]
pub fn old_backups(engine: Shared, keep: usize) -> Vec<BackupView> {
    engine.old_backups(keep)
}

#[tauri::command(async)]
pub fn clean_backups(engine: Shared, keep: usize, ids: Vec<String>) -> Result<Cleaned> {
    engine.clean(keep, &ids)
}

/// Asks for a folder. `None` if the user closed the dialog.
#[tauri::command(async)]
pub fn add_folder(app: AppHandle, engine: Shared) -> Result<Option<Snapshot>> {
    pick(&app)?.map(|folder| engine.add_folder(&folder)).transpose()
}

#[tauri::command(async)]
pub fn remove_folder(engine: Shared, id: Id) -> Result<Snapshot> {
    engine.remove_folder(id)
}

#[tauri::command(async)]
pub fn set_password(engine: Shared, password: String) -> Result<Snapshot> {
    engine.set_password(&password)
}

#[tauri::command(async)]
pub fn remove_password(engine: Shared) -> Result<Snapshot> {
    engine.remove_password()
}

/// Tries the password of a backup.
#[tauri::command(async)]
pub fn unlock(engine: Shared, id: String, ids: Vec<Id>, password: String) -> Result<()> {
    engine.unlock(&id, &ids, password)
}

#[tauri::command(async)]
pub fn ask_to_notify(engine: Shared) {
    if engine.can_notify() {
        macos::ask_to_notify();
    }
}

/// Only if the user is looking at something else. The icon of the Dock jumps even without permission.
#[tauri::command(async)]
pub fn notify(window: tauri::WebviewWindow, engine: Shared, title: String, text: String) {
    if window.is_focused().unwrap_or(true) {
        return;
    }
    let _ = window.request_user_attention(Some(tauri::UserAttentionType::Informational));
    if engine.can_notify() {
        macos::notify(&title, &text);
    }
}

#[tauri::command(async)]
pub fn show_backup(app: AppHandle, engine: Shared, id: String) -> Result<()> {
    let path = engine.path_of(&id)?;
    let opener = app.opener();
    let shown =
        if path.is_dir() { opener.open_path(path.to_string_lossy(), None::<&str>) } else { opener.reveal_item_in_dir(path) };
    shown.map_err(|e| AppError::new("io", e.to_string()))
}

/// Asks where to restore. `None` if the user closed the dialog.
#[tauri::command(async)]
pub fn choose_target(app: AppHandle, engine: Shared) -> Result<Option<String>> {
    pick(&app)?.map(|folder| engine.choose_target(&folder)).transpose()
}

/// What is already where these sections go.
#[tauri::command(async)]
pub fn existing(engine: Shared, id: String, ids: Vec<Id>, picks: Option<Vec<usize>>, elsewhere: bool) -> Result<Vec<Existing>> {
    engine.existing(&id, &ids, picks.as_deref(), elsewhere)
}

#[tauri::command(async)]
pub fn restore(
    app: AppHandle,
    engine: Shared,
    id: String,
    ids: Vec<Id>,
    picks: Option<Vec<usize>>,
    mode: Mode,
    elsewhere: bool,
) -> Result<Report> {
    engine.restore(&id, &ids, picks.as_deref(), mode, elsewhere, &mut |progress| {
        let _ = app.emit("progress", progress);
    })
}

/// macOS asks for the password of the NAS if it does not have it.
#[tauri::command(async)]
pub fn connect_destination(app: AppHandle, engine: Shared) -> Result<()> {
    let Some(address) = engine.address()? else { return Ok(()) };
    app.opener().open_url(address, None::<&str>).map_err(|e| AppError::new("io", e.to_string()))
}

#[tauri::command(async)]
pub fn open_programs(engine: Shared) -> Open {
    engine.open()
}

#[tauri::command(async)]
pub fn quit_program(engine: Shared, program: Program) {
    if engine.place.fictional {
        let file = match program {
            Program::Brave => crate::DEMO_BRAVE,
            Program::Claude => crate::DEMO_CLAUDE,
        };
        let _ = std::fs::remove_file(engine.place.home.join(file));
    } else {
        macos::quit(program);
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
