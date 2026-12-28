//! How a backup or a restoration is going, section by section.

use crate::sections::Id;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const MOST_NOTES: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Waiting,
    Packing,
    Verifying,
    Verified,
    Unpacking,
    Restored,
    /// Only for looking: the archive was read whole and is good.
    Checking,
    Good,
    /// It is done, but something in it could not be read or written.
    Warned,
    Skipped,
    Failed,
    Cancelled,
}

impl State {
    pub fn is_done(self) -> bool {
        matches!(self, Self::Verified | Self::Restored | Self::Good | Self::Warned)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub id: Id,
    pub state: State,
    /// Size of the archive.
    pub archived: u64,
    /// Files in the archive, when it was only checked.
    pub files: u64,
    /// Why it was skipped or failed. The interface translates it.
    pub reason: Option<&'static str>,
    pub detail: String,
    /// What could not be read or written. Only the first ones; `note_count` has them all.
    pub notes: Vec<String>,
    pub note_count: usize,
    /// Homebrew could not list what it has.
    pub no_brewfile: bool,
    /// Where the restoration left what was there before.
    pub kept: Vec<String>,
    /// Folders that stayed out because they can be built again.
    pub left_out: usize,
}

impl Outcome {
    pub fn note(&mut self, notes: Vec<String>) {
        self.note_count += notes.len();
        let room = MOST_NOTES.saturating_sub(self.notes.len());
        self.notes.extend(notes.into_iter().take(room));
    }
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
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub sections: Vec<Outcome>,
    /// The folder of this backup, or where it was restored, to show it. `None` if nothing was done.
    pub folder: Option<String>,
    /// Unix times.
    pub started: u64,
    pub ended: u64,
    pub bytes: u64,
    pub archived: u64,
    /// The copy of the app that goes with the backup could not be saved.
    pub no_app: bool,
    /// The restoration left the list of Homebrew in this home folder.
    pub brewfile: bool,
    #[serde(skip)]
    pub path: Option<PathBuf>,
}

impl Report {
    /// Nothing failed and nobody cancelled it.
    pub fn is_whole(&self) -> bool {
        self.path.is_some() && self.sections.iter().all(|one| one.state.is_done() || one.state == State::Skipped)
    }
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_secs())
}

pub struct Run<'a> {
    pub outcomes: Vec<Outcome>,
    weights: Vec<u64>,
    start: Instant,
    last: Option<Instant>,
    /// Bytes that moved, and how long that took.
    pub moved: u64,
    pub moving: Duration,
    tell: &'a mut dyn FnMut(&Progress),
}

impl<'a> Run<'a> {
    pub fn new(sections: impl Iterator<Item = (Id, u64)>, tell: &'a mut dyn FnMut(&Progress)) -> Self {
        let (outcomes, weights) = sections
            .map(|(id, weight)| {
                let outcome = Outcome {
                    id,
                    state: State::Waiting,
                    archived: 0,
                    files: 0,
                    reason: None,
                    detail: String::new(),
                    notes: Vec::new(),
                    note_count: 0,
                    no_brewfile: false,
                    kept: Vec::new(),
                    left_out: 0,
                };
                // Even an empty section takes a moment.
                (outcome, weight.max(1 << 16))
            })
            .unzip();
        Self { outcomes, weights, start: Instant::now(), last: None, moved: 0, moving: Duration::ZERO, tell }
    }

    /// Few times per second, unless something changed.
    pub fn report(&mut self, current: usize, part: f64, changed: bool) {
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
        let seconds = self.moving.as_secs_f64();
        let rate = (seconds > 1.0).then(|| (self.moved as f64 / seconds) as u64);
        (self.tell)(&Progress { sections: &self.outcomes, part, overall, elapsed: elapsed as u64, remaining, rate });
    }
}
