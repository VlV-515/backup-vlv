#![deny(unsafe_code)]

mod archive;
mod backup;
mod commands;
mod crypto;
mod destination;
mod engine;
mod error;
mod files;
mod history;
mod library;
mod macos;
mod measure;
mod menu;
mod place;
mod progress;
mod putting;
mod restore;
mod sections;
mod settings;
#[cfg(test)]
mod tests;
mod update;

use backup::{Open, Secrets, Tools};
use engine::Engine;
use place::Place;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, RunEvent, Window, WindowEvent};

const MAIN: &str = "main";
/// In a fictional home, Brave is open while this file exists.
const DEMO_BRAVE: &str = "Library/Application Support/BraveSoftware/Brave-Browser/SingletonLock";
const DEMO_CLAUDE: &str = ".demo-claude";

/// The `.app` that is running, if it is packaged.
fn own_app() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?.canonicalize().ok()?;
    program.ancestors().find(|path| path.extension().is_some_and(|extension| extension == "app")).map(Path::to_path_buf)
}

/// The Trash of a fictional home. Never the real one.
fn fictional_trash(place: &Place, path: &Path) -> error::Result<()> {
    let trash = place.home.join(".Trash");
    std::fs::create_dir_all(&trash)?;
    Ok(std::fs::rename(path, trash.join(path.file_name().unwrap_or_default()))?)
}

/// The Keychain of a fictional home. Never the real one.
const DEMO_KEYCHAIN: &str = ".demo-keychain";
const FICTIONAL_SECRETS: Secrets = Secrets {
    read: |place| match std::fs::read_to_string(place.home.join(DEMO_KEYCHAIN)) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    },
    keep: |place, text| Ok(std::fs::write(place.home.join(DEMO_KEYCHAIN), text)?),
};
const KEYCHAIN: Secrets = Secrets { read: |_| macos::read_passwords(), keep: |_, text| macos::keep_passwords(text) };

fn tools(place: &Place) -> Tools {
    if place.fictional {
        // Never what this Mac really has.
        let brew = place.home.join(".demo-brew");
        let open = |place: &Place| {
            let has = |file| place.home.join(file).exists();
            Open { brave: has(DEMO_BRAVE), claude: has(DEMO_CLAUDE), claude_code: false }
        };
        return Tools {
            open,
            brew: brew.is_file().then_some(brew),
            secrets: FICTIONAL_SECRETS,
            trash: fictional_trash,
            app: own_app(),
        };
    }
    let brew = ["/opt/homebrew/bin/brew", "/usr/local/bin/brew"].map(Path::new).into_iter().find(|path| path.is_file());
    Tools {
        open: |_| macos::open(),
        brew: brew.map(Path::to_path_buf),
        secrets: KEYCHAIN,
        trash: |_, path| macos::trash(path),
        app: own_app(),
    }
}

fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.unminimize().and_then(|()| window.show()).and_then(|()| window.set_focus());
    }
}

/// Closing the window quits the app, but not in the middle of a backup without asking.
fn on_window(window: &Window, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event
        && window.state::<Arc<Engine>>().is_running()
    {
        api.prevent_close();
        let _ = window.emit("go", "leaving");
    }
}

pub fn run() {
    let mut words = std::env::args_os().skip(1);
    if words.next().is_some_and(|word| word == "--decrypt") {
        std::process::exit(words.next().map_or(2, |path| crypto::decrypt_to_output(Path::new(&path))));
    }
    let place = match Place::current() {
        Ok(place) => place,
        Err(error) => {
            eprintln!("Backup vlv: {error}");
            std::process::exit(1);
        }
    };
    let tools = tools(&place);
    let home = place.home.clone();
    let engine = Arc::new(Engine::new(place, tools));

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || show(&handle));
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(engine)
        .manage(update::Pending::default())
        .setup(|app| {
            // Only here: a second copy of the app never gets this far.
            std::thread::spawn(move || restore::clean_old_stages(&home, true));
            let settings = app.state::<Arc<Engine>>().settings();
            menu::set(app.handle(), settings.map_or(settings::Language::English, |settings| settings.preferences.language))?;
            Ok(())
        })
        .on_menu_event(|app, event| menu::on_click(app, event.id().as_ref()))
        .on_window_event(on_window)
        .invoke_handler(tauri::generate_handler![
            commands::load,
            commands::reset_settings,
            commands::save_settings,
            commands::has_full_access,
            commands::measure,
            commands::destination,
            commands::choose_destination,
            commands::connect_destination,
            commands::open_programs,
            commands::quit_program,
            commands::back_up,
            commands::stop,
            commands::backups,
            commands::look_elsewhere,
            commands::read_backup,
            commands::show_backup,
            commands::choose_target,
            commands::existing,
            commands::restore,
            commands::open_files,
            commands::browse,
            commands::close_files,
            commands::history,
            commands::old_backups,
            commands::clean_backups,
            commands::add_folder,
            commands::remove_folder,
            commands::set_password,
            commands::remove_password,
            commands::unlock,
            commands::ask_to_notify,
            commands::notify,
            commands::open_backup,
            commands::quit,
            commands::open_page,
            update::check_update,
            update::download_update,
            update::install_update,
        ])
        .build(tauri::generate_context!())
        .expect("failed to start the app");
    app.run(|app, event| {
        // The Dock and a shutdown quit without closing the window: at least nothing stays half written.
        if let RunEvent::Exit = event {
            app.state::<Arc<Engine>>().stop_and_wait(Duration::from_secs(5));
        }
    });
}
