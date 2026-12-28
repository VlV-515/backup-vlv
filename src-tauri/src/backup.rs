//! One backup: section by section, each one verified before the next.

use crate::archive::{self, Job, Step};
use crate::destination::Destination;
use crate::error::{AppError, Result};
use crate::measure::Size;
use crate::place::Place;
use crate::sections::{Id, Section};
use serde::Serialize;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Restores a backup without the app. A copy goes in every backup.
const RESCUE: &[u8] = include_bytes!("../../rescue/respaldo-mac.sh");
const RESCUE_NAME: &str = "respaldo-mac.sh";
/// Of the work of a section, how much is reading and compressing. The rest is checking it.
const PACKING: f64 = 0.8;
const MOST_NOTES: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Waiting,
    Packing,
    Verifying,
    Verified,
    /// Verified, but something in it could not be read.
    Warned,
    Skipped,
    Failed,
    Cancelled,
}

impl State {
    fn is_saved(self) -> bool {
        matches!(self, Self::Verified | Self::Warned)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub id: Id,
    pub state: State,
    /// Size of the archive.
    pub archived: u64,
    /// Why it was skipped or failed. The interface translates it.
    pub reason: Option<&'static str>,
    pub detail: String,
    /// What could not be read. Only the first ones; `note_count` has them all.
    pub notes: Vec<String>,
    pub note_count: usize,
    /// Homebrew could not list what it has.
    pub no_brewfile: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Progress<'a> {
    pub sections: &'a [Outcome],
    /// Of the section that is running, and of everything. From 0 to 1.
    pub part: f64,
    pub overall: f64,
    /// Seconds.
    pub elapsed: u64,
    pub remaining: Option<u64>,
    /// Bytes per second.
    pub rate: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub sections: Vec<Outcome>,
    /// The folder of this backup, to show it. `None` if nothing was saved.
    pub folder: Option<String>,
    /// Unix times.
    pub started: u64,
    pub ended: u64,
    pub bytes: u64,
    pub archived: u64,
    #[serde(skip)]
    pub path: Option<PathBuf>,
}

impl Report {
    /// Nothing failed and nobody cancelled it.
    pub fn is_whole(&self) -> bool {
        self.path.is_some() && self.sections.iter().all(|one| one.state.is_saved() || one.state == State::Skipped)
    }
}

/// What the backup needs from this Mac. The tests change it.
#[derive(Clone)]
pub struct Tools {
    pub is_brave_open: fn(&Place) -> bool,
    pub brew: Option<PathBuf>,
}

pub struct Plan<'a> {
    pub place: &'a Place,
    pub tools: &'a Tools,
    pub destination: &'a Destination,
    pub sections: Vec<(&'static Section, Size)>,
    /// `27DIC2026`.
    pub stamp: String,
}

/// Today, as the rescue script writes it.
pub fn stamp() -> Result<String> {
    const MONTHS: [&str; 12] = ["ENE", "FEB", "MAR", "ABR", "MAY", "JUN", "JUL", "AGO", "SEP", "OCT", "NOV", "DIC"];
    let output = Command::new("/bin/date").arg("+%d %m %Y").env("LC_ALL", "C").output()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let mut parts = text.split_whitespace();
    let mut read = || {
        let (day, month, year) = (parts.next()?, parts.next()?, parts.next()?);
        let month = MONTHS.get(month.parse::<usize>().ok()?.checked_sub(1)?)?;
        Some(format!("{day}{month}{year}"))
    };
    read().ok_or_else(|| AppError::new("io", "no date"))
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_secs())
}

/// The folder of the day, or another one if a section is already there. Nothing is ever replaced.
fn folder_for(root: &Path, stamp: &str, sections: &[(&Section, Size)]) -> PathBuf {
    let taken = |folder: &Path| {
        sections.iter().any(|(section, _)| {
            let output = folder.join(format!("{}-{stamp}.tar.gz", section.name));
            output.exists() || archive::partial_of(&output).exists()
        })
    };
    let mut folder = root.join(stamp);
    let mut number = 2;
    while taken(&folder) {
        folder = root.join(format!("{stamp}-{number}"));
        number += 1;
    }
    folder
}

struct Run<'a> {
    outcomes: Vec<Outcome>,
    weights: Vec<u64>,
    start: Instant,
    last: Option<Instant>,
    /// Bytes that tar sent, and how long that took.
    packed: u64,
    packing: Duration,
    tell: &'a mut dyn FnMut(&Progress),
}

impl Run<'_> {
    /// Few times per second, unless something changed.
    fn report(&mut self, current: usize, part: f64, changed: bool) {
        if !changed && self.last.is_some_and(|last| last.elapsed() < Duration::from_millis(150)) {
            return;
        }
        self.last = Some(Instant::now());
        let total: u64 = self.weights.iter().sum();
        let before: u64 = self.weights[..current].iter().sum();
        let overall = ((before as f64 + self.weights[current] as f64 * part) / total as f64).min(1.0);
        let elapsed = self.start.elapsed().as_secs_f64();
        // At first it would be a guess.
        let remaining = (elapsed > 3.0 && overall > 0.01).then(|| (elapsed * (1.0 - overall) / overall).ceil() as u64);
        let seconds = self.packing.as_secs_f64();
        let rate = (seconds > 1.0).then(|| (self.packed as f64 / seconds) as u64);
        (self.tell)(&Progress { sections: &self.outcomes, part, overall, elapsed: elapsed as u64, remaining, rate });
    }
}

pub fn run(plan: &Plan, stop: &AtomicBool, tell: &mut dyn FnMut(&Progress)) -> Result<Report> {
    let started = now();
    let folder = folder_for(&plan.destination.path, &plan.stamp, &plan.sections);
    std::fs::create_dir_all(&folder).map_err(|e| AppError::new("write", e.to_string()))?;
    let waiting = |(section, _): &(&Section, Size)| Outcome {
        id: section.id,
        state: State::Waiting,
        archived: 0,
        reason: None,
        detail: String::new(),
        notes: Vec::new(),
        note_count: 0,
        no_brewfile: false,
    };
    let mut run = Run {
        outcomes: plan.sections.iter().map(waiting).collect(),
        // Even an empty section takes a moment.
        weights: plan.sections.iter().map(|(_, size)| size.weight.max(1 << 16)).collect(),
        start: Instant::now(),
        last: None,
        packed: 0,
        packing: Duration::ZERO,
        tell,
    };
    // Why the rest cannot continue either.
    let mut ending: Option<&'static str> = None;
    for index in 0..plan.sections.len() {
        if stop.load(Ordering::Relaxed) {
            run.outcomes[index].state = State::Cancelled;
            continue;
        }
        if let Some(reason) = ending {
            (run.outcomes[index].state, run.outcomes[index].reason) = (State::Failed, Some(reason));
            continue;
        }
        if let Err(error) = save_section(plan, &folder, index, stop, &mut run) {
            // What a disk answers after it left says little.
            let code = match error.code {
                "stopped" | "brave_open" | "missing" | "denied" => error.code,
                _ if !plan.destination.is_connected() => "disconnected",
                other => other,
            };
            if code == "disconnected" || code == "no_space" {
                ending = Some(code);
            }
            let outcome = &mut run.outcomes[index];
            outcome.detail = error.detail;
            (outcome.state, outcome.reason) = match code {
                "stopped" => (State::Cancelled, None),
                "brave_open" | "missing" => (State::Skipped, Some(code)),
                _ => (State::Failed, Some(code)),
            };
        }
        run.report(index, 1.0, true);
    }

    let saved = run.outcomes.iter().any(|one| one.state.is_saved());
    if !saved {
        // It only works if it is empty: it can have archives of an earlier backup.
        let _ = std::fs::remove_dir(&folder);
    }
    let sizes = plan.sections.iter().map(|(_, size)| size.bytes);
    Ok(Report {
        archived: run.outcomes.iter().map(|one| one.archived).sum(),
        bytes: run.outcomes.iter().zip(sizes).filter(|(one, _)| one.state.is_saved()).map(|(_, bytes)| bytes).sum(),
        folder: saved.then(|| plan.place.show(&folder)),
        path: saved.then_some(folder),
        started,
        ended: now(),
        sections: run.outcomes,
    })
}

fn save_section(plan: &Plan, folder: &Path, index: usize, stop: &AtomicBool, run: &mut Run) -> Result<()> {
    let (section, size) = &plan.sections[index];
    let home = &plan.place.home;
    // Its databases change while it is open, and the copy could be useless.
    if section.id == Id::Brave && (plan.tools.is_brave_open)(plan.place) {
        return Err(AppError::new("brave_open", ""));
    }
    let here: Vec<_> = section.items.iter().filter(|(from, _)| home.join(from).exists()).collect();
    let is_denied = |from: &str| {
        let path = home.join(from);
        let error = if path.is_dir() { std::fs::read_dir(&path).err() } else { std::fs::File::open(&path).err() };
        error.is_some_and(|error| error.kind() == ErrorKind::PermissionDenied)
    };
    if !here.is_empty() && here.iter().all(|(from, _)| is_denied(from)) {
        return Err(AppError::new("denied", ""));
    }

    run.outcomes[index].state = State::Packing;
    run.report(index, 0.0, true);

    // Inside the archive everything hangs from one folder with the date. Here it is made of symlinks to the real files.
    let work = tempfile::tempdir()?;
    let (stage, top) = (work.path().join("stage"), format!("{}-{}", section.name, plan.stamp));
    let mut members = Vec::new();
    let mut add = |source: &Path, to: &str| -> Result<()> {
        let member = format!("{top}/{to}");
        let place = stage.join(&member);
        std::fs::create_dir_all(place.parent().unwrap_or(&stage))?;
        std::os::unix::fs::symlink(source, place)?;
        members.push(member);
        Ok(())
    };
    for (from, to) in here {
        add(&home.join(from), to)?;
    }
    if section.id == Id::Home
        && let Some(brew) = &plan.tools.brew
    {
        let list = work.path().join("Brewfile");
        if list_brew(brew, home, &list, stop) {
            add(&list, "Brewfile")?;
        } else {
            run.outcomes[index].no_brewfile = true;
        }
    }
    if members.is_empty() {
        return Err(AppError::new("missing", ""));
    }

    let output = folder.join(format!("{top}.tar.gz"));
    let job = Job { stage: &stage, members: &members, excluded: section.excluded, output: &output };
    let (packed_before, packing_before, begun) = (run.packed, run.packing, Instant::now());
    let packed = archive::pack(&job, stop, &mut |step, bytes| match step {
        Step::Packing => {
            run.packed = packed_before + bytes;
            run.packing = packing_before + begun.elapsed();
            run.report(index, PACKING * (bytes as f64 / size.weight.max(1) as f64).min(1.0), false);
        }
        Step::Verifying => {
            let changed = run.outcomes[index].state != State::Verifying;
            run.outcomes[index].state = State::Verifying;
            let raw = (run.packed - packed_before).max(1);
            run.report(index, PACKING + (1.0 - PACKING) * (bytes as f64 / raw as f64).min(1.0), changed);
        }
    })?;

    let outcome = &mut run.outcomes[index];
    outcome.archived = packed.archived;
    let notes = notes(plan.place, size, packed.complaints);
    outcome.note_count = notes.len();
    outcome.notes = notes.into_iter().take(MOST_NOTES).collect();
    let clean = outcome.note_count == 0 && !outcome.no_brewfile;
    outcome.state = if clean { State::Verified } else { State::Warned };
    leave_rescue(folder);
    Ok(())
}

/// What could not be read: the paths that were found while measuring, and what tar says of anything else.
fn notes(place: &Place, size: &Size, complaints: Vec<String>) -> Vec<String> {
    let mut sockets = size.sockets;
    let is_known = |line: &str| {
        let has_name = |path: &PathBuf| path.file_name().is_some_and(|name| line.contains(&*name.to_string_lossy()));
        !size.unreadable.is_empty() && line.starts_with("Couldn't list extended attributes")
            || size.unreadable.iter().any(has_name)
    };
    let mut others = complaints;
    others.retain(|line| {
        // tar also complains about the attributes of each socket.
        if sockets > 0 && line.starts_with("Could not pack extended attributes") {
            sockets -= 1;
            return false;
        }
        !is_known(line)
    });
    size.unreadable.iter().map(|path| place.show(path)).chain(others).collect()
}

fn leave_rescue(folder: &Path) {
    let path = folder.join(RESCUE_NAME);
    if !path.exists() && std::fs::write(&path, RESCUE).is_ok() {
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    }
}

/// Writes what Homebrew has installed. It never updates anything.
fn list_brew(brew: &Path, home: &Path, into: &Path, stop: &AtomicBool) -> bool {
    const LIMIT: Duration = Duration::from_secs(120);
    let folder = brew.parent().unwrap_or(Path::new("/usr/bin")).display();
    let mut command = Command::new(brew);
    command.args(["bundle", "dump", "--force"]).arg(format!("--file={}", into.display())).current_dir(home);
    command.env("PATH", format!("{folder}:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin")).env("LC_ALL", "en_US.UTF-8");
    command.env("HOMEBREW_NO_AUTO_UPDATE", "1").env("HOMEBREW_NO_ANALYTICS", "1").env("HOMEBREW_NO_ENV_HINTS", "1");
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let Ok(mut child) = command.spawn() else { return false };
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success() && into.is_file(),
            Ok(None) if start.elapsed() < LIMIT && !stop.load(Ordering::Relaxed) => {
                std::thread::sleep(Duration::from_millis(100));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}
