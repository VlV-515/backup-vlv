//! The menu of the app. Quit is our own: the one of macOS would not ask during a backup.

use crate::settings::Language;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager};

pub fn set(app: &AppHandle, language: Language) -> tauri::Result<()> {
    let t = |english: &'static str, spanish: &'static str| if language == Language::Spanish { spanish } else { english };
    let own = |id: &str, text: &str, keys: Option<&str>| MenuItem::with_id(app, id, text, true, keys);
    let line = || PredefinedMenuItem::separator(app);
    let main = Submenu::with_items(
        app,
        "Backup vlv",
        true,
        &[
            &own("about", t("About Backup vlv", "Acerca de Backup vlv"), None)?,
            &own("update", t("Check for Updates…", "Buscar actualizaciones…"), None)?,
            &line()?,
            &own("settings", t("Settings…", "Ajustes…"), Some("Cmd+,"))?,
            &line()?,
            &PredefinedMenuItem::hide(app, Some(t("Hide Backup vlv", "Ocultar Backup vlv")))?,
            &PredefinedMenuItem::hide_others(app, Some(t("Hide Others", "Ocultar otros")))?,
            &line()?,
            &own("quit", t("Quit Backup vlv", "Salir de Backup vlv"), Some("Cmd+Q"))?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        t("Edit", "Edición"),
        true,
        &[
            &PredefinedMenuItem::copy(app, Some(t("Copy", "Copiar")))?,
            &PredefinedMenuItem::select_all(app, Some(t("Select All", "Seleccionar todo")))?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        t("Window", "Ventana"),
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some(t("Minimize", "Minimizar")))?,
            &PredefinedMenuItem::fullscreen(app, Some(t("Full Screen", "Pantalla completa")))?,
            &PredefinedMenuItem::close_window(app, Some(t("Close", "Cerrar")))?,
        ],
    )?;
    app.set_menu(Menu::with_items(app, &[&main, &edit, &window])?)?;
    Ok(())
}

pub fn on_click(app: &AppHandle, id: &str) {
    if id != "quit" {
        let _ = app.emit("go", id);
        return;
    }
    // Closing the window asks first if a backup is running.
    match app.get_webview_window(crate::MAIN) {
        Some(window) => {
            let _ = window.close();
        }
        None => app.exit(0),
    }
}
