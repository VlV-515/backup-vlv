//! The state of the app. Decides what can run and with what; the interface only sends ids.

use crate::backup::{self, Open, Plan, Tools};
use crate::crypto::{self, Password};
use crate::destination::{self, DestinationView};
use crate::error::{AppError, Result};
use crate::files::{Listing, Page};
use crate::history::{self, Event, Job};
use crate::library::{self, BackupView, Catalog, Found, Kind, Part};
use crate::macos::Awake;
use crate::measure::{Size, measure};
use crate::place::Place;
use crate::progress::{Progress, Report};
use crate::restore::{self, Existing, Mode};
use crate::sections::{Id, SECTIONS, Section};
use crate::settings::{self, Preferences, Settings};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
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
    /// A new version took the place of this one, which is about to close.
    replaced: AtomicBool,
    last: Mutex<Option<PathBuf>>,
    /// Folders where the user looked for backups, and those that were found.
    looked: Mutex<Vec<PathBuf>>,
    found: Mutex<Vec<Found>>,
    /// What is in the backups with only one archive. Reading them takes long.
    catalogs: Mutex<HashMap<String, Catalog>>,
    /// Where to restore, if not in the home folder.
    target: Mutex<Option<PathBuf>>,
    /// The files of the section where the user is choosing.
    listing: Mutex<Option<Listing>>,
    /// Passwords that the user gave for older backups, until the app quits.
    passwords: Mutex<Vec<Password>>,
    /// Archives that a password already opened. Trying takes a while.
    opened: Mutex<HashSet<PathBuf>>,
}

#[derive(Serialize)]
pub struct Cleaned {
    pub moved: usize,
    /// Why it did not go on.
    pub failed: Option<AppError>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub settings: Preferences,
    /// What this Mac has.
    pub sections: Vec<Id>,
    pub last_backup: Option<u64>,
    /// New backups have a password.
    pub encrypts: bool,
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
            replaced: AtomicBool::new(false),
            last: Mutex::default(),
            looked: Mutex::default(),
            found: Mutex::default(),
            catalogs: Mutex::default(),
            target: Mutex::default(),
            listing: Mutex::default(),
            passwords: Mutex::default(),
            opened: Mutex::default(),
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
        // The folders that the user added always appear, or nobody could remove them.
        SECTIONS
            .iter()
            .filter(move |section| section.is_here(&self.place.home) || section.id == Id::Home && has_brew)
            .chain(self.folders())
    }

    fn folders(&self) -> Vec<&'static Section> {
        self.settings().map(|settings| settings.folders).unwrap_or_default().into_iter().map(Id::section).collect()
    }

    /// Everything that could be saved, whether it is here or not.
    fn known(&self) -> Vec<&'static Section> {
        SECTIONS.iter().chain(self.folders()).collect()
    }

    /// Adds a folder of the home folder as another section.
    pub fn add_folder(&self, folder: &Path) -> Result<Snapshot> {
        let folder = folder.canonicalize()?;
        let outside = || AppError::new("outside_home", self.place.show(&folder));
        let path = folder.strip_prefix(&self.place.home).ok().filter(|path| !path.as_os_str().is_empty()).ok_or_else(outside)?;
        let overlaps = |item: &str| path.starts_with(item) || Path::new(item).starts_with(path);
        let same = self.known().into_iter().find(|section| section.items.iter().any(|(from, _)| overlaps(from)));
        if same.is_some() {
            return Err(AppError::new("already_saved", self.place.show(&folder)));
        }
        if self.settings()?.destination.is_some_and(|destination| destination.path.starts_with(&folder)) {
            return Err(AppError::new("holds_destination", ""));
        }
        let id = path.to_str().and_then(Id::own).ok_or_else(|| AppError::new("bad_name", ""))?;
        self.change(|settings| settings.folders.push(id))?;
        self.snapshot()
    }

    /// Only from the list: the folder and its backups stay.
    pub fn remove_folder(&self, id: Id) -> Result<Snapshot> {
        self.change(|settings| {
            settings.folders.retain(|one| *one != id);
            settings.preferences.unchecked.retain(|one| *one != id);
        })?;
        self.snapshot()
    }

    pub fn snapshot(&self) -> Result<Snapshot> {
        let settings = self.settings()?;
        Ok(Snapshot {
            sections: self.sections_here().map(|section| section.id).collect(),
            last_backup: settings.last_backup,
            encrypts: settings.encrypts,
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

    /// From now on, every backup has this password. The earlier ones are kept, for the backups that have them.
    pub fn set_password(&self, text: &str) -> Result<Snapshot> {
        self.settings()?;
        crypto::check(text)?;
        let earlier = (self.tools.secrets.read)(&self.place)?.unwrap_or_default();
        let all: Vec<_> = std::iter::once(text).chain(earlier.lines().filter(|one| *one != text)).collect();
        (self.tools.secrets.keep)(&self.place, &all.join("\n"))?;
        self.change(|settings| settings.encrypts = true)?;
        self.snapshot()
    }

    /// New backups have no password. The older ones still need theirs, so this Mac does not forget it.
    pub fn remove_password(&self) -> Result<Snapshot> {
        self.change(|settings| settings.encrypts = false)?;
        self.snapshot()
    }

    /// The first one is that of the new backups.
    fn saved_passwords(&self) -> Result<Vec<Password>> {
        let saved = (self.tools.secrets.read)(&self.place)?.unwrap_or_default();
        Ok(saved.lines().map(|line| Password::from(line.to_owned())).collect())
    }

    /// The first archive of these sections that no password opened yet.
    fn locked(&self, backup: &Found, ids: &[Id]) -> Option<PathBuf> {
        let Kind::Sections(archives) = &backup.kind else { return None };
        let opened = lock(&self.opened);
        let paths = archives.iter().filter(|(id, ..)| ids.contains(id)).map(|(_, path, _)| path);
        paths.filter(|path| crypto::is_encrypted(path)).find(|path| !opened.contains(*path)).cloned()
    }

    /// What can open these sections. `locked` if the user has to give a password.
    fn keys(&self, backup: &Found, ids: &[Id]) -> Result<Vec<Password>> {
        if !backup.is_encrypted() {
            return Ok(Vec::new());
        }
        let mut keys = lock(&self.passwords).clone();
        // Without the Keychain the user can still write it.
        keys.extend(self.saved_passwords().unwrap_or_default());
        self.try_keys(backup, ids, &keys)?;
        Ok(keys)
    }

    /// Only with one archive: each try takes half a second, and the rest almost always has the same password.
    fn try_keys(&self, backup: &Found, ids: &[Id], keys: &[Password]) -> Result<()> {
        while let Some(path) = self.locked(backup, ids) {
            let tried = crypto::opens(&path, keys);
            if tried.as_ref().is_err_and(|error| error.code == "locked") {
                return tried;
            }
            lock(&self.opened).insert(path);
            // A damaged one says nothing of the password. The restoration tells about it, and the rest goes on.
            if tried.is_ok() {
                break;
            }
        }
        Ok(())
    }

    /// Tries a password for these sections, and remembers it until the app quits.
    pub fn unlock(&self, id: &str, ids: &[Id], text: String) -> Result<()> {
        let backup = self.backup(id)?;
        let password = Password::from(text);
        self.try_keys(&backup, ids, std::slice::from_ref(&password)).map_err(|_| AppError::new("wrong_password", ""))?;
        lock(&self.passwords).insert(0, password);
        Ok(())
    }

    pub fn destination(&self) -> Result<Option<DestinationView>> {
        Ok(self.settings()?.destination.map(|destination| destination.view(&self.place)))
    }

    pub fn choose_destination(&self, folder: &Path) -> Result<Option<DestinationView>> {
        let chosen = destination::choose(&self.place, folder, &self.known())?;
        self.change(|settings| settings.destination = Some(chosen))?;
        self.destination()
    }

    /// Address of the NAS, for macOS to connect it.
    pub fn address(&self) -> Result<Option<String>> {
        Ok(self.settings()?.destination.and_then(|destination| destination.address))
    }

    /// A fictional home does not bother the user, unless a test wants to see it.
    pub fn can_notify(&self) -> bool {
        self.tools.app.is_some() && (!self.place.fictional || std::env::var_os("BACKUP_NOTIFY").is_some())
    }

    pub fn open(&self) -> Open {
        (self.tools.open)(&self.place)
    }

    /// Measures every section at the same time, and tells each one as soon as it is ready.
    pub fn measure(&self, tell: &(dyn Fn(Measured) + Sync)) {
        let never = AtomicBool::new(false);
        let skips = self.skips();
        std::thread::scope(|scope| {
            for section in self.sections_here() {
                let never = &never;
                scope.spawn(move || {
                    let size = measure(&self.place.home, section, skips, never);
                    let measured = Measured { id: section.id, bytes: size.bytes, denied: size.denied };
                    lock(&self.sizes).insert(section.id, size);
                    tell(measured);
                });
            }
        });
    }

    fn skips(&self) -> bool {
        self.settings().is_ok_and(|settings| settings.preferences.skip_rebuildable)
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
        let busy = Busy(&self.busy);
        if self.replaced.load(Ordering::SeqCst) {
            return Err(AppError::new("busy", ""));
        }
        self.stop.store(false, Ordering::SeqCst);
        Ok(busy)
    }

    /// Puts a new version of the app in place of this one. Never while something runs, and nothing starts after.
    pub fn replace_app(&self, install: impl FnOnce() -> Result<()>) -> Result<()> {
        let _busy = self.begin()?;
        install()?;
        self.replaced.store(true, Ordering::SeqCst);
        Ok(())
    }

    pub fn back_up(&self, ids: &[Id], tell: &mut dyn FnMut(&Progress)) -> Result<Report> {
        let _busy = self.begin()?;
        let destination = self.settings()?.destination.ok_or_else(|| AppError::new("no_destination", ""))?;
        if !destination.is_connected() {
            return Err(AppError::new("disconnected", ""));
        }
        destination::check_outside(&self.place, &destination.path, &self.known())?;
        // Never without it if the user asked for it.
        let password = if self.settings()?.encrypts {
            Some(self.saved_passwords()?.into_iter().next().ok_or_else(|| AppError::new("no_password", ""))?)
        } else {
            None
        };
        let chosen: Vec<_> = self.sections_here().filter(|section| ids.contains(&section.id)).collect();
        if chosen.is_empty() {
            return Err(AppError::new("nothing", ""));
        }
        let _awake = Awake::new();
        let (known, skips) = (lock(&self.sizes).clone(), self.skips());
        let size_of = |section: &Section| {
            let measured = known.get(&section.id).filter(|size| size.skips == skips).cloned();
            measured.unwrap_or_else(|| measure(&self.place.home, section, skips, &self.stop))
        };
        let sections = chosen.into_iter().map(|section| (section, size_of(section))).collect();
        let plan = Plan {
            place: &self.place,
            tools: &self.tools,
            destination: &destination,
            sections,
            password,
            stamp: backup::stamp()?,
        };
        let report = backup::run(&plan, &self.stop, tell)?;
        *lock(&self.last) = report.path.clone();
        history::add(&self.place, Job::Backup, &report);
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
            encrypted: one.is_encrypted(),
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

    /// `picks` are some files of the section that is open, instead of all of `ids`.
    pub fn existing(&self, id: &str, ids: &[Id], picks: Option<&[usize]>, elsewhere: bool) -> Result<Vec<Existing>> {
        let backup = self.backup(id)?;
        let (section, paths) = self.picked(&backup, picks)?.unzip();
        let is_full = !matches!(backup.kind, Kind::Sections(_));
        let ids = section.map_or_else(|| ids.to_vec(), |section| vec![section]);
        self.keys(&backup, &ids)?;
        Ok(restore::existing(&self.place, &self.target(elsewhere)?, &ids, paths.as_deref(), is_full))
    }

    fn picked(&self, backup: &Found, picks: Option<&[usize]>) -> Result<Option<(Id, Vec<String>)>> {
        let Some(picks) = picks else { return Ok(None) };
        let listing = lock(&self.listing);
        let listing =
            listing.as_ref().filter(|listing| listing.backup == backup.id).ok_or_else(|| AppError::new("unread", ""))?;
        let paths = listing.chosen(picks);
        if paths.is_empty() { Err(AppError::new("nothing", "")) } else { Ok(Some((listing.section, paths))) }
    }

    /// Reads the names of what a section has, to choose some.
    pub fn open_files(&self, id: &str, section: Id, tell: &mut dyn FnMut(f64)) -> Result<Page> {
        let backup = self.backup(id)?;
        let _busy = self.begin()?;
        let _awake = Awake::new();
        let catalog = lock(&self.catalogs).get(id).cloned();
        let listing =
            restore::read_files(&backup, catalog.as_ref(), section, &self.keys(&backup, &[section])?, &self.stop, tell)?;
        let page = listing.browse(None);
        *lock(&self.listing) = Some(listing);
        Ok(page)
    }

    pub fn browse(&self, folder: Option<usize>, words: &str) -> Result<Page> {
        let listing = lock(&self.listing);
        let listing = listing.as_ref().ok_or_else(|| AppError::new("unread", ""))?;
        Ok(if words.trim().is_empty() { listing.browse(folder) } else { listing.search(words.trim()) })
    }

    /// The list can be long.
    pub fn close_files(&self) {
        *lock(&self.listing) = None;
    }

    pub fn history(&self) -> Vec<Event> {
        history::load(&self.place)
    }

    /// What is not needed to have the last copies of everything.
    pub fn old_backups(&self, keep: usize) -> Vec<BackupView> {
        library::old(&lock(&self.found), keep).iter().map(|one| self.view(one)).collect()
    }

    /// Moves to the Trash, of what the user saw, only what is still old.
    pub fn clean(&self, keep: usize, ids: &[String]) -> Result<Cleaned> {
        self.backups()?;
        let _busy = self.begin()?;
        let old: Vec<_> = library::old(&lock(&self.found), keep).into_iter().filter(|one| ids.contains(&one.id)).collect();
        let mut cleaned = Cleaned { moved: 0, failed: None };
        for one in old {
            if let Err(error) = (self.tools.trash)(&self.place, &one.path) {
                cleaned.failed = Some(error);
                break;
            }
            cleaned.moved += 1;
        }
        Ok(cleaned)
    }

    pub fn restore(
        &self,
        id: &str,
        ids: &[Id],
        picks: Option<&[usize]>,
        mode: Mode,
        elsewhere: bool,
        tell: &mut dyn FnMut(&Progress),
    ) -> Result<Report> {
        let backup = self.backup(id)?;
        let target = if mode == Mode::Check { self.place.home.clone() } else { self.target(elsewhere)? };
        let catalog = lock(&self.catalogs).get(id).cloned();
        let available = self.view(&backup).sections.ok_or_else(|| AppError::new("unread", ""))?;
        let picked = self.picked(&backup, picks)?;
        let ids = picked.as_ref().map_or(ids, |(section, _)| std::slice::from_ref(section));
        let sections: Vec<_> = available.iter().map(|part| part.id).filter(|id| ids.contains(id)).collect();
        if sections.is_empty() {
            return Err(AppError::new("nothing", ""));
        }
        let _busy = self.begin()?;
        let keys = self.keys(&backup, &sections)?;
        let _awake = Awake::new();
        let plan = restore::Plan {
            place: &self.place,
            tools: &self.tools,
            backup: &backup,
            catalog: catalog.as_ref(),
            sections,
            mode,
            target: &target,
            picks: picked.as_ref().map(|(_, paths)| paths.as_slice()),
            passwords: &keys,
        };
        let report = restore::run(&plan, &self.stop, tell)?;
        history::add(&self.place, if mode == Mode::Check { Job::Check } else { Job::Restore }, &report);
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
