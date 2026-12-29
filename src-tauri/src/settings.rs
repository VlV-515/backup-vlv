//! What the app remembers, in one JSON file.

use crate::destination::Destination;
use crate::error::{AppError, Result};
use crate::place::Place;
use crate::sections::Id;
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "en")]
    English,
    #[serde(rename = "es")]
    Spanish,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    System,
    Dark,
    Light,
}

/// What the interface can change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub language: Language,
    pub theme: Theme,
    /// Sections that the user unchecked. The rest are backed up, also those of a later version.
    pub unchecked: Vec<Id>,
    /// Shows the backup in Finder when it ends.
    pub open_when_done: bool,
    /// Says when it ends, if the user is in another app.
    pub notify_when_done: bool,
    /// Leaves out what can be downloaded or built again.
    pub skip_rebuildable: bool,
    /// Looks for new versions of the app on its own.
    pub auto_update: bool,
    /// The user already answered the first screen, about Full Disk Access.
    pub welcomed: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            language: Language::English,
            theme: Theme::System,
            unchecked: Vec::new(),
            open_when_done: true,
            notify_when_done: true,
            skip_rebuildable: false,
            auto_update: true,
            welcomed: false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    #[serde(flatten)]
    pub preferences: Preferences,
    pub destination: Option<Destination>,
    /// Folders that the user added.
    pub folders: Vec<Id>,
    /// New backups have a password. It is in the Keychain, not here.
    pub encrypts: bool,
    /// Unix time of the last backup that ended well.
    pub last_backup: Option<u64>,
}

fn file(place: &Place) -> PathBuf {
    place.data().join("settings.json")
}

pub fn load(place: &Place) -> Result<Settings> {
    let text = match std::fs::read(file(place)) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Settings::default()),
        Err(error) => return Err(AppError::new("settings", error.to_string())),
    };
    serde_json::from_slice(&text).map_err(|e| AppError::new("settings", e.to_string()))
}

pub fn save(place: &Place, settings: &Settings) -> Result<()> {
    let write = || -> std::io::Result<()> {
        std::fs::create_dir_all(place.data())?;
        let draft = file(place).with_extension("json.new");
        std::fs::write(&draft, serde_json::to_vec_pretty(settings)?)?;
        std::fs::rename(draft, file(place))
    };
    write().map_err(|e| AppError::new("save", e.to_string()))
}

/// Puts a damaged file aside, so the user can start over without losing it.
pub fn reset(place: &Place) -> Result<()> {
    let old = file(place);
    if old.exists() && load(place).is_err() {
        std::fs::rename(&old, old.with_extension("damaged.json"))?;
    }
    Ok(())
}
