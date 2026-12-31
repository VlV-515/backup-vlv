//! Brings a backup back. Each archive is read whole and checked before anything of the user moves.

use crate::archive::{END, literal, lock, read_complaints, trailing_zeros};
use crate::backup::Tools;
use crate::crypto::{self, Opened, Password};
use crate::error::{AppError, Result};
use crate::files::Listing;
use crate::library::{BREWFILE, Catalog, Found, Kind, inner, items_of, name_of, rest_of};
use crate::place::Place;
use crate::progress::{Progress, Report, Run, State, now};
use crate::putting;
use crate::sections::Id;
use flate2::read::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const CHUNK: usize = 1 << 20;
/// Of the work of a section, how much is unpacking. The rest is putting it in its place.
const UNPACKING: f64 = 0.97;
/// Folders where the app unpacks, next to where things go.
const STAGE: &str = ".backup-vlv-restore-";
/// First the small ones. `claude` goes last: it is what more programs use.
const ORDER: [Id; 11] =
    [Id::Home, Id::Ssh, Id::Gpg, Id::Tauri, Id::Desktop, Id::Pictures, Id::Documents, Id::Music, Id::Sites, Id::Brave, Id::Claude];

/// Own folders go before Brave.
fn rank(id: Id) -> usize {
    ORDER.iter().position(|one| *one == id).map_or(17, |position| position * 2)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// What is there now stays next to it, with another name.
    Replace,
    /// Adds what is missing and updates what is older.
    Merge,
    /// Reads the backup and changes nothing.
    Check,
}

pub struct Plan<'a> {
    pub place: &'a Place,
    pub tools: &'a Tools,
    pub backup: &'a Found,
    /// What the backup has. Needed if everything is in one archive.
    pub catalog: Option<&'a Catalog>,
    pub sections: Vec<Id>,
    pub mode: Mode,
    pub target: &'a Path,
    /// Only these paths of the only section, and not all of it.
    pub picks: Option<&'a [String]>,
    /// For the archives that have one.
    pub passwords: &'a [Password],
}

/// A path inside the backup, and where it goes in the home folder.
type Pair = (String, String);

/// What a section has to put in its place.
fn pairs(id: Id, picks: Option<&[String]>, is_full: bool) -> Vec<Pair> {
    let Some(picks) = picks else {
        return items_of(id).map(|(item, path)| (inner(id, item, is_full), path.to_owned())).collect();
    };
    let of = |pick: &String| {
        items_of(id)
            .find_map(|(item, path)| rest_of(&inner(id, item, is_full), pick).map(|rest| (pick.clone(), format!("{path}{rest}"))))
    };
    picks.iter().filter_map(of).collect()
}

/// What a section would find in its place.
#[derive(Debug, Clone, Serialize)]
pub struct Existing {
    pub id: Id,
    pub paths: Vec<String>,
}

pub fn existing(place: &Place, target: &Path, sections: &[Id], picks: Option<&[String]>, is_full: bool) -> Vec<Existing> {
    let of = |id: &Id| Existing {
        id: *id,
        paths: pairs(*id, picks, is_full)
            .into_iter()
            .map(|(_, path)| target.join(path))
            .filter(|path| path.symlink_metadata().is_ok())
            .map(|path| place.show(&path))
            .collect(),
    };
    sections.iter().map(of).filter(|one| !one.paths.is_empty()).collect()
}

/// What tar receives.
enum Source<'a> {
    Archive(&'a Path, &'a [Password]),
    /// A folder that was already unpacked, and which of its parts.
    Folder(&'a Path, Vec<String>),
}

enum Stream {
    Archive(Box<MultiGzDecoder<BufReader<Opened<Tracked>>>>),
    Folder(ChildStdout),
}

/// Counts what is really read from the disk.
struct Tracked(File, Arc<AtomicU64>);

impl Read for Tracked {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        let count = self.0.read(into)?;
        self.1.fetch_add(count as u64, Ordering::Relaxed);
        Ok(count)
    }
}

impl Read for Stream {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Archive(archive) => archive.read(into),
            Self::Folder(output) => output.read(into),
        }
    }
}

fn tar() -> Command {
    let mut tar = Command::new("/usr/bin/tar");
    tar.env("LC_ALL", "en_US.UTF-8").stderr(Stdio::piped());
    tar
}

/// Sends a backup to tar and reads it to its last byte, so that the checksum is always compared.
/// With `into` it unpacks there; without it, it only lists. `tell` gets how much was read, from 0 to 1.
fn pump(
    source: &Source,
    into: Option<(&Path, &[String])>,
    stop: &AtomicBool,
    each: &mut (dyn FnMut(&str) + Send),
    tell: &mut dyn FnMut(f64, u64),
) -> Result<Vec<String>> {
    let damaged = |e: std::io::Error| AppError::new("damaged", e.to_string());
    let read = Arc::new(AtomicU64::new(0));
    let mut packer: Option<Child> = None;
    let (mut stream, length) = match source {
        Source::Archive(path, passwords) => {
            let length = path.metadata().map_err(damaged)?.len();
            let start = || Ok(Tracked(File::open(path)?, read.clone()));
            let reader = BufReader::with_capacity(CHUNK, crypto::open(crypto::is_encrypted(path), passwords, start)?);
            (Stream::Archive(Box::new(MultiGzDecoder::new(reader))), length)
        }
        Source::Folder(folder, members) => {
            let mut command = tar();
            command.args(["-c", "-f", "-", "-C"]).arg(folder.parent().unwrap_or(folder)).arg("--").args(members);
            let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).spawn()?;
            let output = child.stdout.take().ok_or_else(|| AppError::new("tar", "no output"))?;
            packer = Some(child);
            (Stream::Folder(output), 0)
        }
    };

    let mut command = tar();
    match into {
        // `-p`: with the permissions that it had.
        Some((folder, members)) => command.args(["-x", "-p", "-f", "-", "-C"]).arg(folder).arg("--").args(members),
        None => command.args(["-t", "-f", "-"]),
    };
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    let (input, output, errors) = (child.stdin.take(), child.stdout.take(), child.stderr.take());
    let (Some(input), Some(output), Some(errors)) = (input, output, errors) else {
        return Err(AppError::new("tar", "no output"));
    };
    let packer_errors = packer.as_mut().and_then(|packer| packer.stderr.take());
    let child = Mutex::new(child);
    let (ended, full) = (AtomicBool::new(false), AtomicBool::new(false));

    let result = std::thread::scope(|scope| {
        scope.spawn(|| {
            while !ended.load(Ordering::Relaxed) {
                // Without space macOS stops working well, so it does not get there.
                let is_full = into.is_some_and(|(folder, _)| !has_room(folder, 0));
                full.fetch_or(is_full, Ordering::Relaxed);
                if is_full || stop.load(Ordering::Relaxed) {
                    let _ = lock(&child).kill();
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        let complaints = scope.spawn(|| read_complaints(errors));
        let packing = scope.spawn(|| packer_errors.map(read_complaints).unwrap_or_default());
        let lines = scope.spawn(move || {
            let mut reader = BufReader::new(output);
            let mut line = Vec::new();
            while reader.read_until(b'\n', &mut line).is_ok_and(|count| count > 0) {
                each(String::from_utf8_lossy(&line).trim_end_matches('\n'));
                line.clear();
            }
        });
        let feed = || -> Result<()> {
            let mut input = Some(input);
            let mut chunk = vec![0; CHUNK];
            let (mut raw, mut empty) = (0u64, 0usize);
            loop {
                if stop.load(Ordering::Relaxed) {
                    return Err(AppError::new("stopped", ""));
                }
                if full.load(Ordering::Relaxed) {
                    return Err(AppError::new("no_space", ""));
                }
                let count = match stream.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(count) => count,
                    Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                    Err(error) => return Err(damaged(error)),
                };
                empty = trailing_zeros(&chunk[..count], empty);
                raw += count as u64;
                // tar leaves when it has what it needs. The rest is still read, for the checksum.
                if input.as_mut().is_some_and(|input| input.write_all(&chunk[..count]).is_err()) {
                    input = None;
                }
                let part = if length == 0 { 0.0 } else { read.load(Ordering::Relaxed) as f64 / length as f64 };
                tell(part.min(1.0), raw);
            }
            if empty < END {
                return Err(AppError::new("damaged", "it ends too soon"));
            }
            Ok(())
        };
        let result = feed();
        if result.is_err() {
            let _ = lock(&child).kill();
            if let Some(packer) = &mut packer {
                let _ = packer.kill();
            }
        }
        let status = wait(&child);
        ended.store(true, Ordering::Relaxed);
        let _ = lines.join();
        let mut complaints = complaints.join().unwrap_or_default();
        complaints.extend(packing.join().unwrap_or_default());
        result?;
        if full.load(Ordering::Relaxed) {
            return Err(AppError::new("no_space", ""));
        }
        if stop.load(Ordering::Relaxed) {
            return Err(AppError::new("stopped", ""));
        }
        if let Some(line) = complaints.iter().find(|line| line.contains("No space left")) {
            return Err(AppError::new("no_space", line.clone()));
        }
        if !status?.success() && complaints.is_empty() {
            complaints.push("tar".into());
        }
        Ok(complaints)
    });
    if let Some(mut packer) = packer {
        let _ = packer.wait();
    }
    result
}

/// Whether this fits and leaves some space for macOS.
fn has_room(folder: &Path, bytes: u64) -> bool {
    rustix::fs::statfs(folder).is_ok_and(|disk| {
        let size = u64::from(disk.f_bsize);
        disk.f_bavail * size > bytes + (disk.f_blocks * size / 20).min(500_000_000)
    })
}

/// Without holding the lock, so that it can still be stopped.
fn wait(child: &Mutex<Child>) -> std::io::Result<std::process::ExitStatus> {
    loop {
        if let Some(status) = lock(child).try_wait()? {
            return Ok(status);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The names of everything that a section has.
pub fn read_files(
    backup: &Found,
    catalog: Option<&Catalog>,
    id: Id,
    passwords: &[Password],
    stop: &AtomicBool,
    tell: &mut dyn FnMut(f64),
) -> Result<Listing> {
    let is_full = !matches!(backup.kind, Kind::Sections(_));
    let source = match &backup.kind {
        Kind::Sections(_) => Source::Archive(backup.archive_of(id).ok_or_else(|| AppError::new("missing", ""))?, passwords),
        Kind::Archive => Source::Archive(&backup.path, &[]),
        Kind::Folder => Source::Folder(&backup.path, members(id, catalog)),
    };
    let mut listing = Listing::new(&backup.id, id, items_of(id).map(|(item, _)| inner(id, item, is_full)).collect());
    pump(&source, None, stop, &mut |line| listing.add(line), &mut |part, _| tell(part))?;
    Ok(listing)
}

/// The items of a section in a backup that has everything together.
fn members(id: Id, catalog: Option<&Catalog>) -> Vec<String> {
    let Some(catalog) = catalog else { return Vec::new() };
    let here = items_of(id).filter(|(item, _)| catalog.items.contains(&(id, *item)));
    here.map(|(item, _)| format!("{}/{}", catalog.top, inner(id, item, true))).collect()
}

/// Finds out what a backup with everything in one archive has. It reads it whole.
pub fn read_catalog(backup: &Found, stop: &AtomicBool, tell: &mut dyn FnMut(f64)) -> Result<Catalog> {
    let mut catalog = Catalog::default();
    match &backup.kind {
        Kind::Sections(archives) => {
            for (id, ..) in archives {
                catalog.items.extend(items_of(*id).map(|(item, _)| (*id, item)));
            }
        }
        Kind::Archive => {
            pump(&Source::Archive(&backup.path, &[]), None, stop, &mut |line| catalog.add(line, None), &mut |part, _| {
                tell(part)
            })?;
        }
        Kind::Folder => {
            catalog.top = backup.path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
            let all = ORDER.iter().flat_map(|id| items_of(*id).map(|(item, _)| (*id, item)));
            catalog.items = all.filter(|(id, item)| backup.path.join(inner(*id, item, true)).exists()).collect();
        }
    }
    Ok(catalog)
}

/// An archive, and which of the chosen sections it has.
struct Unit<'a> {
    source: Option<&'a Path>,
    bytes: u64,
    sections: Vec<usize>,
}

pub fn run(plan: &Plan, stop: &AtomicBool, tell: &mut dyn FnMut(&Progress)) -> Result<Report> {
    let started = now();
    let mut chosen = plan.sections.clone();
    chosen.sort_by_key(|id| rank(*id));
    let units: Vec<Unit> = match &plan.backup.kind {
        Kind::Sections(archives) => {
            let find = |(index, id): (usize, &Id)| {
                let (_, path, bytes) = archives.iter().find(|(one, ..)| one == id)?;
                Some(Unit { source: Some(path), bytes: *bytes, sections: vec![index] })
            };
            chosen.iter().enumerate().filter_map(find).collect()
        }
        Kind::Archive => {
            vec![Unit { source: Some(&plan.backup.path), bytes: plan.backup.bytes, sections: (0..chosen.len()).collect() }]
        }
        Kind::Folder => vec![Unit { source: None, bytes: 0, sections: (0..chosen.len()).collect() }],
    };
    if plan.mode != Mode::Check {
        clean_old_stages(plan.target, plan.target == plan.place.home);
        std::fs::create_dir_all(plan.target).map_err(|e| AppError::new("write", e.to_string()))?;
        // Unpacked it takes more, but nobody knows how much.
        let chosen_bytes = units.iter().map(|unit| unit.bytes).sum::<u64>();
        if !matches!(plan.backup.kind, Kind::Archive) && !has_room(plan.target, chosen_bytes) {
            return Err(AppError::new("no_space", ""));
        }
    }
    let weight = |index: usize| {
        let unit = units.iter().find(|unit| unit.sections.contains(&index));
        unit.map_or(0, |unit| unit.bytes / unit.sections.len() as u64)
    };
    let mut run = Run::new(chosen.iter().enumerate().map(|(index, id)| (*id, weight(index))), tell);
    let stamp = stamp()?;
    let (mut brewfile, mut ending) = (false, None);
    for unit in &units {
        let mut left = Vec::new();
        for index in &unit.sections {
            let (state, reason) = if stop.load(Ordering::Relaxed) {
                (State::Cancelled, None)
            } else if let Some(reason) = ending {
                (State::Failed, Some(reason))
            } else if let Some(reason) = blocked(plan, chosen[*index]) {
                (State::Skipped, Some(reason))
            } else {
                left.push(*index);
                continue;
            };
            (run.outcomes[*index].state, run.outcomes[*index].reason) = (state, reason);
        }
        if left.is_empty() {
            continue;
        }
        if let Err(error) = bring(plan, &chosen, unit, &left, &stamp, stop, &mut run, &mut brewfile) {
            if error.code == "no_space" {
                ending = Some("no_space");
            }
            for index in &left {
                let outcome = &mut run.outcomes[*index];
                // Some could be in their place already.
                if outcome.state.is_done() || outcome.state == State::Failed {
                    continue;
                }
                outcome.detail.clone_from(&error.detail);
                (outcome.state, outcome.reason) =
                    if error.code == "stopped" { (State::Cancelled, None) } else { (State::Failed, Some(error.code)) };
            }
        }
        if let Some(last) = left.last() {
            run.report(*last, 1.0, true);
        }
    }
    // If it only looked, what there is to show is the backup.
    let shown = if plan.mode == Mode::Check { &plan.backup.path } else { plan.target };
    let done = run.outcomes.iter().any(|one| one.state.is_done());
    Ok(Report {
        archived: run.outcomes.iter().filter(|one| one.state.is_done()).map(|one| one.archived).sum(),
        bytes: 0,
        folder: done.then(|| plan.place.show(shown)),
        path: done.then(|| shown.to_path_buf()),
        started,
        ended: now(),
        no_app: false,
        brewfile,
        sections: run.outcomes,
    })
}

/// Programs that would write on top of what is restored, or read it half done.
fn blocked(plan: &Plan, id: Id) -> Option<&'static str> {
    if plan.mode == Mode::Check {
        return None;
    }
    let holds = |path: &str| plan.target.join(path).canonicalize().is_ok_and(|path| plan.backup.path.starts_with(path));
    if plan.mode == Mode::Replace
        && pairs(id, plan.picks, !matches!(plan.backup.kind, Kind::Sections(_))).iter().any(|(_, path)| holds(path))
    {
        // Replacing it would move the backup while it is read.
        return Some("holds_backup");
    }
    if plan.target != plan.place.home {
        return None;
    }
    let open = (plan.tools.open)(plan.place);
    match id {
        Id::Brave if open.brave => Some("brave_open"),
        Id::Claude if open.claude || open.claude_code => Some("claude_open"),
        _ => None,
    }
}

/// Deleted when it goes away. It only has copies.
struct Stage(PathBuf);

impl Drop for Stage {
    fn drop(&mut self) {
        putting::discard(&self.0);
    }
}

/// What a restoration left if the Mac turned off in the middle. In another folder it could be of another Mac,
/// so there it has to be old.
pub fn clean_old_stages(target: &Path, all: bool) {
    let is_old = |path: &Path| {
        let modified = path.metadata().and_then(|about| about.modified()).ok();
        modified.and_then(|time| time.elapsed().ok()).is_some_and(|age| age > Duration::from_secs(24 * 3600))
    };
    let entries = std::fs::read_dir(target).into_iter().flatten().flatten();
    // First the list: deleting takes time, and a new one could begin.
    let stages: Vec<_> = entries.filter(|entry| entry.file_name().to_string_lossy().starts_with(STAGE)).collect();
    for path in stages.iter().map(std::fs::DirEntry::path).filter(|path| all || is_old(path)) {
        putting::discard(&path);
    }
}

#[allow(clippy::too_many_arguments)]
fn bring(
    plan: &Plan,
    chosen: &[Id],
    unit: &Unit,
    left: &[usize],
    stamp: &str,
    stop: &AtomicBool,
    run: &mut Run,
    brewfile: &mut bool,
) -> Result<()> {
    let is_full = !matches!(plan.backup.kind, Kind::Sections(_));
    let checking = plan.mode == Mode::Check;
    for index in left {
        run.outcomes[*index].state = if checking { State::Checking } else { State::Unpacking };
    }
    let first = left[0];
    run.report(first, 0.0, true);

    // Of a big archive, only what was chosen.
    let mut members = Vec::new();
    let mut only_these = Vec::new();
    if is_full {
        members.extend(left.iter().flat_map(|index| self::members(chosen[*index], plan.catalog)));
        if members.is_empty() {
            return Err(AppError::new("missing", ""));
        }
    }
    if let Some(picks) = plan.picks {
        // Whatever the folder of the archive is called.
        only_these.extend(picks.iter().map(|pick| format!("*/{}", literal(pick))));
    }
    let source = match unit.source {
        Some(path) => Source::Archive(path, plan.passwords),
        None => Source::Folder(&plan.backup.path, members.clone()),
    };
    // Next to its place, so that putting it there is only a change of name.
    let stage = if checking {
        None
    } else {
        let folder = tempfile::Builder::new().prefix(STAGE).tempdir_in(plan.target);
        Some(Stage(folder.map_err(|e| AppError::new("write", e.to_string()))?.keep()))
    };
    let only = if is_full { None } else { left.first().map(|index| chosen[*index]) };
    let mut catalog = Catalog::default();
    let (moved_before, moving_before, begun) = (run.moved, run.moving, Instant::now());
    let count = left.len() as f64;
    let mut wanted = if plan.picks.is_some() { only_these } else { members.clone() };
    let complaints = loop {
        let complaints = pump(
            &source,
            stage.as_ref().map(|stage| (stage.0.as_path(), wanted.as_slice())),
            stop,
            &mut |line| catalog.add(line, only),
            &mut |part, bytes| {
                run.moved = moved_before + bytes;
                run.moving = moving_before + begun.elapsed();
                // With several sections in one archive, the bar goes over all of them.
                let at = part * UNPACKING * count;
                let current = (at as usize).min(left.len() - 1);
                run.report(left[current], (at - current as f64).min(1.0), false);
            },
        )?;
        // The content of a hard link is in another file, which was not chosen: everything is unpacked, and only
        // what was chosen takes its place.
        let is_lost = complaints.iter().any(|line| line.contains("Hard-link target"));
        if !is_lost || wanted == members {
            break complaints;
        }
        wanted.clone_from(&members);
    };

    let share = unit.bytes / left.len() as u64;
    let Some(stage) = stage else {
        for index in left {
            let outcome = &mut run.outcomes[*index];
            outcome.files = catalog.files.get(name_of(chosen[*index])).copied().unwrap_or(0);
            outcome.archived = share;
            outcome.state = if outcome.files == 0 { State::Failed } else { State::Good };
            outcome.reason = (outcome.files == 0).then_some("missing");
        }
        run.outcomes[first].note(complaints);
        return Ok(());
    };
    let top = std::fs::read_dir(&stage.0)?.flatten().map(|entry| entry.path()).find(|path| path.is_dir());
    let top = top.ok_or_else(|| AppError::new("missing", ""))?;
    for index in left {
        let id = chosen[*index];
        let placed = put_section(plan, id, &top, is_full, stamp, &mut run.outcomes[*index]);
        let outcome = &mut run.outcomes[*index];
        outcome.archived = share;
        match placed {
            Ok(has_list) => {
                *brewfile |= has_list;
                outcome.state = if outcome.note_count == 0 { State::Restored } else { State::Warned };
            }
            Err(error) => {
                (outcome.state, outcome.reason, outcome.detail) = (State::Failed, Some(error.code), error.detail);
            }
        }
    }
    if !complaints.is_empty() {
        let outcome = &mut run.outcomes[first];
        outcome.note(complaints);
        if outcome.state == State::Restored {
            outcome.state = State::Warned;
        }
    }
    Ok(())
}

/// Returns whether the list of Homebrew is in its place.
fn put_section(
    plan: &Plan,
    id: Id,
    top: &Path,
    is_full: bool,
    stamp: &str,
    outcome: &mut crate::progress::Outcome,
) -> Result<bool> {
    let (mut found, mut brewfile) = (false, false);
    for (item, path) in pairs(id, plan.picks, is_full) {
        let new = top.join(&item);
        if new.symlink_metadata().is_err() {
            continue;
        }
        found = true;
        putting::free(&new);
        if matches!(id, Id::Ssh | Id::Gpg | Id::Tauri) {
            putting::protect(&new);
        }
        let at = plan.target.join(&path);
        let old = if plan.mode == Mode::Merge {
            let mut merged = putting::Merged::default();
            let done = putting::merge(&new, &at, stamp, &mut merged);
            outcome.note(merged.stayed.iter().map(|path| plan.place.show(path)).collect());
            if done.is_err() {
                // What it already updated is there too.
                outcome.kept.extend(merged.old.iter().map(|path| plan.place.show(path)));
            }
            done?;
            merged.old
        } else {
            putting::replace(&new, &at, stamp)?
        };
        outcome.kept.extend(old.map(|path| plan.place.show(&path)));
        brewfile |= item == BREWFILE;
    }
    if matches!(id, Id::Ssh | Id::Gpg | Id::Tauri) && plan.picks.is_some() {
        // The folder could be new.
        for (_, path) in items_of(id) {
            putting::close(&plan.target.join(path));
        }
    }
    if found { Ok(brewfile) } else { Err(AppError::new("missing", "")) }
}

/// For the name of what was there before, as the script writes it.
fn stamp() -> Result<String> {
    let output = Command::new("/bin/date").arg("+%Y%m%d-%H%M%S").env("LC_ALL", "C").output()?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
