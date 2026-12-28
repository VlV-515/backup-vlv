//! The state of the app. Decides what can run and with what; the interface only sends ids.

use crate::backup::{self, Open, Plan, Tools};
use crate::destination::{self, DestinationView};
use crate::error::{AppError, Result};
use crate::library::{self, BackupView, Catalog, Found, Kind, Part};
use crate::macos::Awake;
use crate::measure::{Size, measure};
use crate::place::Place;
use crate::progress::{Progress, Report};
use crate::restore::{self, Existing, Mode};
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
    /// Folders where the user looked for backups, and those that were found.
    looked: Mutex<Vec<PathBuf>>,
    found: Mutex<Vec<Found>>,
    /// What is in the backups with only one archive. Reading them takes long.
    catalogs: Mutex<HashMap<String, Catalog>>,
    /// Where to restore, if not in the home folder.
    target: Mutex<Option<PathBuf>>,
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
            looked: Mutex::default(),
            found: Mutex::default(),
            catalogs: Mutex::default(),
            target: Mutex::default(),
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

    pub fn open(&self) -> Open {
        (self.tools.open)(&self.place)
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

    /// Only one thing at a time.
    fn begin(&self) -> Result<Busy<'_>> {
        if self.busy.swap(true, Ordering::SeqCst) {
            return Err(AppError::new("busy", ""));
        }
        self.stop.store(false, Ordering::SeqCst);
        Ok(Busy(&self.busy))
    }

    pub fn back_up(&self, ids: &[Id], tell: &mut dyn FnMut(&Progress)) -> Result<Report> {
        let _busy = self.begin()?;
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

    fn view(&self, one: &Found) -> BackupView {
        let sections = match &one.kind {
            Kind::Sections(archives) => {
                Some(archives.iter().map(|(id, _, bytes)| Part { id: *id, bytes: Some(*bytes) }).collect())
            }
            _ => lock(&self.catalogs).get(&one.id).map(parts),
        };
        BackupView {
            id: one.id.clone(),
            date: one.date.clone(),
            number: one.number,
            time: one.time,
            place: self.place.show(one.path.parent().unwrap_or(&one.path)),
            bytes: one.bytes,
            sections,
        }
    }

    /// The backups in the destination, in Downloads, where the script leaves them, and where the user looked.
    pub fn backups(&self) -> Result<Vec<BackupView>> {
        let mut roots: Vec<_> =
            self.settings()?.destination.filter(destination::Destination::is_connected).map(|one| one.path).into_iter().collect();
        // Without the permission macOS would ask, and nobody would know why.
        if self.place.has_full_access() {
            roots.push(self.place.home.join("Downloads"));
        }
        roots.extend(lock(&self.looked).iter().cloned());
        let found = library::find(&roots);
        for one in found.iter().filter(|one| one.kind == Kind::Folder) {
            let catalog = restore::read_catalog(one, &self.stop, &mut |_| {})?;
            lock(&self.catalogs).insert(one.id.clone(), catalog);
        }
        let views = found.iter().map(|one| self.view(one)).collect();
        *lock(&self.found) = found;
        Ok(views)
    }

    /// Also looks in a folder that the user chose.
    pub fn look_in(&self, folder: &Path) -> Result<Vec<BackupView>> {
        let folder = folder.canonicalize()?;
        if library::find(std::slice::from_ref(&folder)).is_empty() {
            return Err(AppError::new("no_backups", self.place.show(&folder)));
        }
        lock(&self.looked).push(folder);
        self.backups()
    }

    fn backup(&self, id: &str) -> Result<Found> {
        let found = lock(&self.found).iter().find(|one| one.id == id).cloned();
        found.filter(|one| one.path.exists()).ok_or_else(|| AppError::new("gone", ""))
    }

    /// What Finder has to show of a backup.
    pub fn path_of(&self, id: &str) -> Result<PathBuf> {
        Ok(self.backup(id)?.path)
    }

    /// Finds out what a backup with only one archive has.
    pub fn read_backup(&self, id: &str, tell: &mut dyn FnMut(f64)) -> Result<BackupView> {
        let backup = self.backup(id)?;
        let _busy = self.begin()?;
        let _awake = Awake::new();
        let catalog = restore::read_catalog(&backup, &self.stop, tell)?;
        lock(&self.catalogs).insert(backup.id.clone(), catalog);
        Ok(self.view(&backup))
    }

    /// Returns how to show it.
    pub fn choose_target(&self, folder: &Path) -> Result<String> {
        let folder = folder.canonicalize()?;
        tempfile::Builder::new()
            .prefix(".backup-vlv-")
            .tempfile_in(&folder)
            .map_err(|e| AppError::new("read_only", e.to_string()))?;
        let shown = self.place.show(&folder);
        *lock(&self.target) = Some(folder);
        Ok(shown)
    }

    fn target(&self, elsewhere: bool) -> Result<PathBuf> {
        if !elsewhere {
            return Ok(self.place.home.clone());
        }
        // It is not created again: the disk could be gone.
        lock(&self.target).clone().filter(|folder| folder.is_dir()).ok_or_else(|| AppError::new("no_target", ""))
    }

    pub fn existing(&self, ids: &[Id], elsewhere: bool) -> Result<Vec<Existing>> {
        Ok(restore::existing(&self.place, &self.target(elsewhere)?, ids))
    }

    pub fn restore(&self, id: &str, ids: &[Id], mode: Mode, elsewhere: bool, tell: &mut dyn FnMut(&Progress)) -> Result<Report> {
        let backup = self.backup(id)?;
        let target = if mode == Mode::Check { self.place.home.clone() } else { self.target(elsewhere)? };
        let catalog = lock(&self.catalogs).get(id).cloned();
        let available = self.view(&backup).sections.ok_or_else(|| AppError::new("unread", ""))?;
        let sections: Vec<_> = available.iter().map(|part| part.id).filter(|id| ids.contains(id)).collect();
        if sections.is_empty() {
            return Err(AppError::new("nothing", ""));
        }
        let _busy = self.begin()?;
        let _awake = Awake::new();
        let plan = restore::Plan {
            place: &self.place,
            tools: &self.tools,
            backup: &backup,
            catalog: catalog.as_ref(),
            sections,
            mode,
            target: &target,
        };
        let report = restore::run(&plan, &self.stop, tell)?;
        *lock(&self.last) = report.path.clone();
        Ok(report)
    }

    /// Folder of the last backup or restoration of this session.
    pub fn last_folder(&self) -> Option<PathBuf> {
        lock(&self.last).clone()
    }
}

fn parts(catalog: &Catalog) -> Vec<Part> {
    catalog.sections().into_iter().map(|id| Part { id, bytes: None }).collect()
}
