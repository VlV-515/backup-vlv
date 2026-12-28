#![deny(unsafe_code)]

mod archive;
mod backup;
mod commands;
mod destination;
mod engine;
mod error;
mod macos;
mod measure;
mod menu;
mod place;
mod sections;
mod settings;
#[cfg(test)]
mod tests;

use backup::Tools;
use engine::Engine;
use place::Place;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, RunEvent, Window, WindowEvent};

const MAIN: &str = "main";
/// In a fictional home, Brave is open while this file exists.
const DEMO_BRAVE: &str = "Library/Application Support/BraveSoftware/Brave-Browser/SingletonLock";

fn tools(place: &Place) -> Tools {
    if place.fictional {
        // Never what this Mac really has.
        let brew = place.home.join(".demo-brew");
        return Tools { is_brave_open: |place| place.home.join(DEMO_BRAVE).exists(), brew: brew.is_file().then_some(brew) };
    }
    let brew = ["/opt/homebrew/bin/brew", "/usr/local/bin/brew"].map(Path::new).into_iter().find(|path| path.is_file());
    Tools { is_brave_open: |_| macos::is_brave_open(), brew: brew.map(Path::to_path_buf) }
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
    let place = match Place::current() {
        Ok(place) => place,
        Err(error) => {
            eprintln!("Backup vlv: {error}");
            std::process::exit(1);
        }
    };
    let tools = tools(&place);
    let engine = Arc::new(Engine::new(place, tools));

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || show(&handle));
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(engine)
        .setup(|app| {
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
            commands::is_brave_open,
            commands::quit_brave,
            commands::back_up,
            commands::stop,
            commands::open_backup,
            commands::quit,
            commands::open_page,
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
