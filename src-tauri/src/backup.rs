//! One backup: section by section, each one verified before the next.

use crate::archive::{self, Job, Step};
use crate::crypto::{self, Password};
use crate::destination::Destination;
use crate::error::{AppError, Result};
use crate::library::MONTHS;
use crate::measure::{Size, measure};
use crate::place::Place;
use crate::progress::{Progress, Report, Run, State, now};
use crate::sections::{Id, Section};
use serde::Serialize;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// The copy of this app that goes in every backup.
pub const APP_NAME: &str = "Backup vlv.app.zip";
/// Of the work of a section, how much is reading and compressing. The rest is checking it.
const PACKING: f64 = 0.8;
/// Programs that change what is backed up or restored.
#[derive(Debug, Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Open {
    pub brave: bool,
    pub claude: bool,
    /// The one of the terminal.
    pub claude_code: bool,
}

/// Where the passwords of the backups are kept, one in each line.
#[derive(Clone, Copy)]
pub struct Secrets {
    pub read: fn(&Place) -> Result<Option<String>>,
    pub keep: fn(&Place, &str) -> Result<()>,
}

/// What the app needs from this Mac. The tests change it.
#[derive(Clone)]
pub struct Tools {
    pub open: fn(&Place) -> Open,
    pub brew: Option<PathBuf>,
    pub secrets: Secrets,
    /// Moves to the Trash.
    pub trash: fn(&Place, &Path) -> Result<()>,
    /// This app. `None` in development, where it is not packaged.
    pub app: Option<PathBuf>,
}

pub struct Plan<'a> {
    pub place: &'a Place,
    pub tools: &'a Tools,
    pub destination: &'a Destination,
    pub sections: Vec<(&'static Section, Size)>,
    pub password: Option<Password>,
    /// `27DIC2026`.
    pub stamp: String,
}

/// Today, as the rescue script writes it.
pub fn stamp() -> Result<String> {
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

/// The folder of the day, or another one if a section is already there. Nothing is ever replaced.
fn folder_for(root: &Path, stamp: &str, sections: &[(&Section, Size)]) -> PathBuf {
    let taken = |folder: &Path| {
        sections.iter().any(|(section, _)| {
            let output = folder.join(format!("{}-{stamp}.tar.gz", section.name));
            let mut encrypted = output.clone().into_os_string();
            encrypted.push(crypto::ENDING);
            [output, encrypted.into()].iter().any(|path| path.exists() || archive::partial_of(path).exists())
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

pub fn run(plan: &Plan, stop: &AtomicBool, tell: &mut dyn FnMut(&Progress)) -> Result<Report> {
    let started = now();
    let folder = folder_for(&plan.destination.path, &plan.stamp, &plan.sections);
    std::fs::create_dir_all(&folder).map_err(|e| AppError::new("write", e.to_string()))?;
    let mut run = Run::new(plan.sections.iter().map(|(section, size)| (section.id, size.weight)), tell);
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

    let saved = run.outcomes.iter().any(|one| one.state.is_done());
    if !saved {
        // It only works if it is empty: it can have archives of an earlier backup.
        let _ = std::fs::remove_dir(&folder);
    }
    // If the disk left, the sections already say so.
    let no_app =
        saved && ending.is_none() && plan.tools.app.as_ref().is_some_and(|app| !leave_app(app, &folder, plan.password.is_some()));
    let sizes = plan.sections.iter().map(|(_, size)| size.bytes);
    Ok(Report {
        archived: run.outcomes.iter().map(|one| one.archived).sum(),
        bytes: run.outcomes.iter().zip(sizes).filter(|(one, _)| one.state.is_done()).map(|(_, bytes)| bytes).sum(),
        folder: saved.then(|| plan.place.show(&folder)),
        path: saved.then_some(folder),
        started,
        ended: now(),
        no_app,
        brewfile: false,
        sections: run.outcomes,
    })
}

fn save_section(plan: &Plan, folder: &Path, index: usize, stop: &AtomicBool, run: &mut Run) -> Result<()> {
    const TRIES: usize = 3;
    let mut last = Ok(());
    for _ in 0..TRIES {
        let (moved, moving) = (run.moved, run.moving);
        last = try_section(plan, folder, index, stop, run);
        // Something could not be opened after looking at everything. The next time it stays out.
        if !last.as_ref().is_err_and(|error| error.code == "unfinished") {
            break;
        }
        (run.moved, run.moving) = (moved, moving);
    }
    last
}

fn try_section(plan: &Plan, folder: &Path, index: usize, stop: &AtomicBool, run: &mut Run) -> Result<()> {
    let (section, expected) = &plan.sections[index];
    let home = &plan.place.home;
    // Its databases change while it is open, and the copy could be useless.
    if section.id == Id::Brave && (plan.tools.open)(plan.place).brave {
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

    // Again, because what was measured when the app opened can be old.
    let size = measure(home, section, expected.skips, stop);
    if stop.load(Ordering::Relaxed) {
        return Err(AppError::new("stopped", ""));
    }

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
    for (from, to) in here.into_iter().filter(|(from, _)| !size.unreadable.contains(&home.join(from))) {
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

    let inside = |path: &PathBuf| {
        let find = |(from, to): &(&str, &str)| Some(format!("{top}/{to}/{}", path.strip_prefix(home.join(from)).ok()?.to_str()?));
        section.items.iter().find_map(find)
    };
    let left_out: Vec<_> = size.rebuildable.iter().chain(&size.unreadable).filter_map(inside).collect();
    let ending = if plan.password.is_some() { crypto::ENDING } else { "" };
    let output = folder.join(format!("{top}.tar.gz{ending}"));
    let job = Job {
        stage: &stage,
        members: &members,
        excluded: section.excluded,
        left_out: &left_out,
        output: &output,
        password: plan.password.as_ref(),
    };
    let (packed_before, packing_before, begun) = (run.moved, run.moving, Instant::now());
    let packed = archive::pack(&job, stop, &mut |step, bytes| match step {
        Step::Packing => {
            run.moved = packed_before + bytes;
            run.moving = packing_before + begun.elapsed();
            run.report(index, PACKING * (bytes as f64 / expected.weight.max(1) as f64).min(1.0), false);
        }
        Step::Verifying => {
            let changed = run.outcomes[index].state != State::Verifying;
            run.outcomes[index].state = State::Verifying;
            let raw = (run.moved - packed_before).max(1);
            run.report(index, PACKING + (1.0 - PACKING) * (bytes as f64 / raw as f64).min(1.0), changed);
        }
    })?;

    let outcome = &mut run.outcomes[index];
    outcome.archived = packed.archived;
    outcome.left_out = size.rebuildable.len();
    let notes = notes(plan.place, &size, packed.complaints);
    outcome.note(notes);
    let clean = outcome.note_count == 0 && !outcome.no_brewfile;
    outcome.state = if clean { State::Verified } else { State::Warned };
    Ok(())
}

/// What could not be read, and what tar says of anything else.
fn notes(place: &Place, size: &Size, complaints: Vec<String>) -> Vec<String> {
    let mut sockets = size.sockets;
    let mut others = complaints;
    others.retain(|line| {
        // tar also complains about the attributes of each socket.
        let of_socket = sockets > 0 && line.starts_with("Could not pack extended attributes");
        sockets -= usize::from(of_socket);
        !of_socket
    });
    size.unreadable.iter().map(|path| place.show(path)).chain(others).collect()
}

/// So that the backup can be restored on a Mac that does not have the app. It is a zip because a NAS can lose
/// the permissions and symlinks of an app. Returns whether it is there.
///
/// With a password it is written again: the one that is there can be of a version that did not know about them.
fn leave_app(app: &Path, folder: &Path, renew: bool) -> bool {
    let path = folder.join(APP_NAME);
    if path.exists() && !renew {
        return true;
    }
    let partial = archive::partial_of(&path);
    let quiet = |command: &mut Command| {
        command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|status| status.success())
    };
    let good = quiet(Command::new("/usr/bin/ditto").args(["-c", "-k", "--sequesterRsrc", "--keepParent"]).arg(app).arg(&partial))
        && quiet(Command::new("/usr/bin/unzip").arg("-tqq").arg(&partial))
        && std::fs::rename(&partial, &path).is_ok();
    if !good {
        let _ = std::fs::remove_file(&partial);
    }
    good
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
