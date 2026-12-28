//! Finds backups, of the app and of the rescue script, and knows what each one has.

use crate::crypto;
use crate::macos;
use crate::sections::{Id, SECTIONS};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

pub const MONTHS: [&str; 12] = ["ENE", "FEB", "MAR", "ABR", "MAY", "JUN", "JUL", "AGO", "SEP", "OCT", "NOV", "DIC"];

/// Where `claude` goes in the backups that the script makes with `--full`.
const FULL_CLAUDE: &str = "Claudio/";
pub const BREWFILE: &str = "Brewfile";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// One archive for each section.
    Sections(Vec<(Id, PathBuf, u64)>),
    /// One archive with everything, from the script.
    Archive,
    /// The same, already unpacked.
    Folder,
}

#[derive(Debug, Clone)]
pub struct Found {
    pub id: String,
    pub path: PathBuf,
    pub kind: Kind,
    /// `2026-12-27`.
    pub date: String,
    /// Which one of that day, from 2.
    pub number: Option<u32>,
    /// Unix time.
    pub time: u64,
    pub bytes: u64,
}

impl Found {
    /// The archive of a section, if it has its own.
    pub fn archive_of(&self, id: Id) -> Option<&Path> {
        let Kind::Sections(archives) = &self.kind else { return None };
        archives.iter().find(|(one, ..)| *one == id).map(|(_, path, _)| path.as_path())
    }

    pub fn is_encrypted(&self) -> bool {
        matches!(&self.kind, Kind::Sections(archives) if archives.iter().any(|(_, path, _)| crypto::is_encrypted(path)))
    }
}

/// What the interface shows.
#[derive(Debug, Clone, Serialize)]
pub struct BackupView {
    pub id: String,
    pub date: String,
    pub number: Option<u32>,
    pub time: u64,
    /// The folder that has it.
    pub place: String,
    pub bytes: u64,
    /// It has a password.
    pub encrypted: bool,
    /// `None` if the backup has to be read to know.
    pub sections: Option<Vec<Part>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Part {
    pub id: Id,
    /// `None` if it shares its archive with others.
    pub bytes: Option<u64>,
}

/// What a backup has: its items, by section, and how many files.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    /// Folder that holds everything inside the archive.
    pub top: String,
    pub items: HashSet<(Id, &'static str)>,
    pub files: BTreeMap<&'static str, u64>,
}

impl Catalog {
    /// One line of the list of tar.
    pub fn add(&mut self, line: &str, only: Option<Id>) {
        let line = line.trim_start_matches("./");
        let Some((top, rest)) = line.split_once('/') else { return };
        if self.top.is_empty() {
            top.clone_into(&mut self.top);
        }
        if let Some((id, item)) = locate(rest, only) {
            self.items.insert((id, item));
            if !line.ends_with('/') {
                *self.files.entry(name_of(id)).or_default() += 1;
            }
        }
    }

    pub fn sections(&self) -> Vec<Id> {
        SECTIONS.iter().map(|section| section.id).filter(|id| self.items.iter().any(|(one, _)| one == id)).collect()
    }
}

pub fn name_of(id: Id) -> &'static str {
    id.section().name
}

/// Every place inside the archive of a section, and its path in the home folder.
pub fn items_of(id: Id) -> impl Iterator<Item = (&'static str, &'static str)> {
    let brew = (id == Id::Home).then_some((BREWFILE, BREWFILE));
    id.section().items.iter().map(|(from, to)| (*to, *from)).chain(brew)
}

/// Path of an item inside a backup, without the folder that holds everything.
pub fn inner(id: Id, item: &str, is_full: bool) -> String {
    if is_full && id == Id::Claude { format!("{FULL_CLAUDE}{item}") } else { item.to_owned() }
}

/// What comes after `item` in a path of an archive: nothing, or something that starts with `/`.
/// tar writes accents apart from their letter, and the name of an own folder can have them.
pub fn rest_of<'a>(item: &str, path: &'a str) -> Option<&'a str> {
    let strip = |item: &str| path.strip_prefix(item).filter(|rest| rest.is_empty() || rest.starts_with('/'));
    strip(item).or_else(|| if item.is_ascii() { None } else { macos::spellings(item).iter().find_map(|item| strip(item)) })
}

/// Whose is a path of the archive. In an archive with only one section, `only` says which.
fn locate(rest: &str, only: Option<Id>) -> Option<(Id, &'static str)> {
    let belongs = |item: &str, path: &str| rest_of(item, path).is_some();
    if let Some(id) = only {
        return items_of(id).find(|(item, _)| belongs(item, rest)).map(|(item, _)| (id, item));
    }
    if let Some(rest) = rest.strip_prefix(FULL_CLAUDE) {
        return items_of(Id::Claude).find(|(item, _)| belongs(item, rest)).map(|(item, _)| (Id::Claude, item));
    }
    let others = SECTIONS.iter().map(|section| section.id).filter(|id| *id != Id::Claude);
    others.flat_map(|id| items_of(id).map(move |(item, _)| (id, item))).find(|(_, item)| belongs(item, rest))
}

/// `27DIC2026` or `27DIC2026-2`.
fn read_name(name: &str) -> Option<(String, Option<u32>)> {
    let (day, number) = match name.split_once('-') {
        Some((day, number)) => (day, Some(number.parse().ok()?)),
        None => (name, None),
    };
    if day.len() != 9 || !day.is_ascii() {
        return None;
    }
    let month = MONTHS.iter().position(|month| *month == &day[2..5])? + 1;
    let (date, year): (u32, u32) = (day[..2].parse().ok()?, day[5..].parse().ok()?);
    (1..=31).contains(&date).then(|| (format!("{year:04}-{month:02}-{date:02}"), number))
}

fn time_of(path: &Path) -> u64 {
    let modified = path.metadata().and_then(|about| about.modified()).ok();
    modified.and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |time| time.as_secs())
}

fn found(path: &Path, name: &str, kind: Kind, time: u64, bytes: u64) -> Option<Found> {
    let (date, number) = read_name(name)?;
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    Some(Found { id: format!("{:016x}", hasher.finish()), path: path.to_path_buf(), kind, date, number, time, bytes })
}

/// The backup that this folder is, if it is one.
pub fn read(folder: &Path) -> Option<Found> {
    let name = folder.file_name()?.to_str()?;
    read_name(name)?;
    let mut archives = Vec::new();
    for entry in std::fs::read_dir(folder).ok()?.flatten() {
        let file = entry.file_name();
        let Some(file) = file.to_str().and_then(|file| file.strip_suffix(crypto::ENDING).unwrap_or(file).strip_suffix(".tar.gz"))
        else {
            continue;
        };
        // An own folder can have `-` in its name; the date is the last part.
        let id = file.rsplit_once('-').filter(|(_, date)| read_name(date).is_some()).and_then(|(name, _)| Id::from_name(name));
        if let (Some(id), Ok(about)) = (id, entry.metadata()) {
            archives.push((id, entry.path(), about.len()));
        }
    }
    if archives.is_empty() {
        let is_full =
            SECTIONS.iter().any(|one| items_of(one.id).any(|(item, _)| folder.join(inner(one.id, item, true)).exists()));
        return is_full.then(|| found(folder, name, Kind::Folder, time_of(folder), 0)).flatten();
    }
    archives.sort_by_key(|(id, ..)| (SECTIONS.iter().position(|section| section.id == *id).unwrap_or(usize::MAX), name_of(*id)));
    let time = archives.iter().map(|(_, path, _)| time_of(path)).max().unwrap_or(0);
    let bytes = archives.iter().map(|(.., bytes)| bytes).sum();
    found(folder, name, Kind::Sections(archives), time, bytes)
}

/// The backups in these folders, or that these folders are. The newest first.
pub fn find(roots: &[PathBuf]) -> Vec<Found> {
    let mut all: Vec<Found> = Vec::new();
    for root in roots {
        all.extend(read(root));
        for path in std::fs::read_dir(root).into_iter().flatten().flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                // The script leaves the archive and also the folder.
                let twin = path.with_extension("tar.gz").exists();
                all.extend(read(&path).filter(|one| one.kind != Kind::Folder || !twin));
            } else if let Some(name) = path.file_name().and_then(|name| name.to_str()?.strip_suffix(".tar.gz")) {
                let bytes = path.metadata().map_or(0, |about| about.len());
                all.extend(found(&path, name, Kind::Archive, time_of(&path), bytes));
            }
        }
    }
    all.sort_by(|a, b| (&b.date, b.time, b.number).cmp(&(&a.date, a.time, a.number)));
    let mut seen = HashSet::new();
    all.retain(|one| seen.insert(one.id.clone()));
    all
}

/// Which backups are not needed to have the last `keep` copies of every section. The newest goes first.
///
/// Each place counts apart: a copy in Downloads does not replace the one of the NAS. What is in one file
/// is never here, because nobody knows what it has.
pub fn old(found: &[Found], keep: usize) -> Vec<Found> {
    let mut copies: std::collections::HashMap<(Option<&Path>, Id), usize> = std::collections::HashMap::new();
    let mut old = Vec::new();
    for one in found {
        let Kind::Sections(archives) = &one.kind else { continue };
        let parent = one.path.parent();
        if archives.iter().all(|(id, ..)| copies.get(&(parent, *id)).is_some_and(|count| *count >= keep.max(1))) {
            old.push(one.clone());
            continue;
        }
        for (id, ..) in archives {
            *copies.entry((parent, *id)).or_default() += 1;
        }
    }
    old
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_names_of_the_folders() {
        assert_eq!(read_name("27DIC2026"), Some(("2026-12-27".into(), None)));
        assert_eq!(read_name("03ENE2027-2"), Some(("2027-01-03".into(), Some(2))));
        for wrong in ["27DEC2026", "99DIC2026", "27DIC26", "notes", "27DIC2026-old", "ñDIC2026x"] {
            assert_eq!(read_name(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn knows_whose_is_each_file() {
        assert_eq!(locate(".config/tool/x", Some(Id::Home)), Some((Id::Home, ".config")));
        assert_eq!(locate(".configure", Some(Id::Home)), None);
        assert_eq!(locate("Claudio/.claude/a", None), Some((Id::Claude, ".claude")));
        assert_eq!(locate("Sites/Claudio/.claude", None), Some((Id::Sites, "Sites")));
        assert_eq!(locate("Brewfile", None), Some((Id::Home, BREWFILE)));
    }

    #[test]
    fn the_last_copy_of_a_section_is_never_old() {
        let one = |path: &str, ids: &[Id]| Found {
            id: path.into(),
            path: path.into(),
            kind: Kind::Sections(ids.iter().map(|id| (*id, PathBuf::new(), 1)).collect()),
            date: String::new(),
            number: None,
            time: 0,
            bytes: 1,
        };
        let full = Found { kind: Kind::Archive, ..one("/nas/full", &[]) };
        let found = [
            one("/nas/5", &[Id::Ssh]),
            one("/mac/5", &[Id::Ssh, Id::Sites]),
            one("/nas/4", &[Id::Ssh, Id::Sites]),
            one("/nas/3", &[Id::Ssh]),
            one("/nas/2", &[Id::Ssh, Id::Sites]),
            one("/nas/1", &[Id::Ssh, Id::Music]),
            full,
        ];
        let ids = |keep| old(&found, keep).into_iter().map(|one| one.id).collect::<Vec<_>>();
        assert_eq!(ids(1), ["/nas/3", "/nas/2"]);
        assert_eq!(ids(0), ids(1));
        assert_eq!(ids(2), ["/nas/3"]);
        assert!(ids(3).is_empty());
    }
}
