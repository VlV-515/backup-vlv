//! What the app did, for the user to look at. Nothing depends on it.

use crate::place::Place;
use crate::progress::{Report, State};
use crate::sections::Id;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const MOST: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Job {
    Backup,
    Restore,
    Check,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Done {
    pub id: Id,
    pub state: State,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub job: Job,
    /// Unix times.
    pub started: u64,
    pub ended: u64,
    pub archived: u64,
    pub folder: Option<String>,
    pub sections: Vec<Done>,
}

fn file(place: &Place) -> PathBuf {
    place.data().join("history.json")
}

/// The newest first.
pub fn load(place: &Place) -> Vec<Event> {
    std::fs::read(file(place)).ok().and_then(|text| serde_json::from_slice(&text).ok()).unwrap_or_default()
}

/// If it cannot be saved, what was done is still good.
pub fn add(place: &Place, job: Job, report: &Report) {
    let sections = report.sections.iter().map(|one| Done { id: one.id, state: one.state }).collect();
    let (started, ended, archived) = (report.started, report.ended, report.archived);
    let mut events = load(place);
    events.insert(0, Event { job, started, ended, archived, folder: report.folder.clone(), sections });
    events.truncate(MOST);
    let write = || -> std::io::Result<()> {
        std::fs::create_dir_all(place.data())?;
        let draft = file(place).with_extension("json.new");
        std::fs::write(&draft, serde_json::to_vec(&events)?)?;
        std::fs::rename(draft, file(place))
    };
    let _ = write();
}
