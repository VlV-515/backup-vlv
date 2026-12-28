//! The state of the app. Decides what can run and with what; the interface only sends ids.

use crate::backup::{self, Plan, Progress, Report, Tools};
use crate::destination::{self, DestinationView};
use crate::error::{AppError, Result};
use crate::macos::Awake;
use crate::measure::{Size, measure};
use crate::place::Place;
use crate::sections::{Id, SECTIONS, Section};
use crate::settings::{self, Preferences, Settings};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub struct Engine {
    pub place: Place,
    tools: Tools,
    settings: Mutex<Result<Settings>>,
    sizes: Mutex<HashMap<Id, Size>>,
    busy: AtomicBool,
    stop: AtomicBool,
    last: Mutex<Option<PathBuf>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub settings: Preferences,
    /// What this Mac has.
    pub sections: Vec<Id>,
    pub last_backup: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Measured {
    pub id: Id,
    pub bytes: u64,
    pub denied: bool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Frees the engine however the backup ends.
struct Busy<'a>(&'a AtomicBool);

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl Engine {
    pub fn new(place: Place, tools: Tools) -> Self {
        let settings = Mutex::new(settings::load(&place));
        Self {
            place,
            tools,
            settings,
            sizes: Mutex::default(),
            busy: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            last: Mutex::default(),
        }
    }

    pub fn settings(&self) -> Result<Settings> {
        lock(&self.settings).clone()
    }

    fn change(&self, change: impl FnOnce(&mut Settings)) -> Result<()> {
        let mut current = lock(&self.settings);
        let mut next = current.clone()?;
        change(&mut next);
        settings::save(&self.place, &next)?;
        *current = Ok(next);
        Ok(())
    }

    fn sections_here(&self) -> impl Iterator<Item = &'static Section> {
        let has_brew = self.tools.brew.is_some();
        SECTIONS.iter().filter(move |section| section.is_here(&self.place.home) || section.id == Id::Home && has_brew)
    }

    pub fn snapshot(&self) -> Result<Snapshot> {
        let settings = self.settings()?;
        Ok(Snapshot {
            sections: self.sections_here().map(|section| section.id).collect(),
            last_backup: settings.last_backup,
            settings: settings.preferences,
        })
    }

    pub fn reset_settings(&self) -> Result<Snapshot> {
        settings::reset(&self.place)?;
        *lock(&self.settings) = settings::load(&self.place);
        self.snapshot()
    }

    pub fn save_preferences(&self, preferences: Preferences) -> Result<Snapshot> {
        self.change(|settings| settings.preferences = preferences)?;
        self.snapshot()
    }

    pub fn destination(&self) -> Result<Option<DestinationView>> {
        Ok(self.settings()?.destination.map(|destination| destination.view(&self.place)))
    }

    pub fn choose_destination(&self, folder: &Path) -> Result<Option<DestinationView>> {
        let chosen = destination::choose(&self.place, folder)?;
        self.change(|settings| settings.destination = Some(chosen))?;
        self.destination()
    }

    /// Address of the NAS, for macOS to connect it.
    pub fn address(&self) -> Result<Option<String>> {
        Ok(self.settings()?.destination.and_then(|destination| destination.address))
    }

    pub fn is_brave_open(&self) -> bool {
        (self.tools.is_brave_open)(&self.place)
    }

    /// Measures every section at the same time, and tells each one as soon as it is ready.
    pub fn measure(&self, tell: &(dyn Fn(Measured) + Sync)) {
        let never = AtomicBool::new(false);
        std::thread::scope(|scope| {
            for section in self.sections_here() {
                let never = &never;
                scope.spawn(move || {
                    let size = measure(&self.place.home, section, never);
                    let measured = Measured { id: section.id, bytes: size.bytes, denied: size.denied };
                    lock(&self.sizes).insert(section.id, size);
                    tell(measured);
                });
            }
        });
    }

    pub fn is_running(&self) -> bool {
        self.busy.load(Ordering::SeqCst)
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    /// Cancels, and gives it time to delete what was unfinished.
    pub fn stop_and_wait(&self, limit: Duration) {
        self.stop();
        let start = Instant::now();
        while self.is_running() && start.elapsed() < limit {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    pub fn back_up(&self, ids: &[Id], tell: &mut dyn FnMut(&Progress)) -> Result<Report> {
        if self.busy.swap(true, Ordering::SeqCst) {
            return Err(AppError::new("busy", ""));
        }
        let _busy = Busy(&self.busy);
        self.stop.store(false, Ordering::SeqCst);
        let destination = self.settings()?.destination.ok_or_else(|| AppError::new("no_destination", ""))?;
        if !destination.is_connected() {
            return Err(AppError::new("disconnected", ""));
        }
        destination::check_outside(&self.place, &destination.path)?;
        let chosen: Vec<_> = self.sections_here().filter(|section| ids.contains(&section.id)).collect();
        if chosen.is_empty() {
            return Err(AppError::new("nothing", ""));
        }
        let _awake = Awake::new();
        let known = lock(&self.sizes).clone();
        let size_of =
            |section: &Section| known.get(&section.id).cloned().unwrap_or_else(|| measure(&self.place.home, section, &self.stop));
        let sections = chosen.into_iter().map(|section| (section, size_of(section))).collect();
        let plan = Plan { place: &self.place, tools: &self.tools, destination: &destination, sections, stamp: backup::stamp()? };
        let report = backup::run(&plan, &self.stop, tell)?;
        *lock(&self.last) = report.path.clone();
        if report.is_whole() {
            // The backup is good even if this cannot be remembered.
            let _ = self.change(|settings| settings.last_backup = Some(report.ended));
        }
        Ok(report)
    }

    /// Folder of the last backup of this session.
    pub fn last_folder(&self) -> Option<PathBuf> {
        lock(&self.last).clone()
    }
}
