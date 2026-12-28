//! One archive: tar reads, Rust compresses straight into the destination, and then reads it all back.
//!
//! The tar of macOS keeps what other tools lose, such as tags and extended attributes.

use crate::crypto::{self, Password, Sink};
use crate::error::{AppError, Result};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const CHUNK: usize = 1 << 20;
/// Two empty blocks: tar writes them only if it got to the end.
pub const END: usize = 1024;

pub struct Job<'a> {
    /// Folder with symlinks to what is archived.
    pub stage: &'a Path,
    /// Paths inside `stage`. Only these symlinks are followed.
    pub members: &'a [String],
    pub excluded: &'a [&'a str],
    /// Only these, by their path inside `stage`.
    pub left_out: &'a [String],
    pub output: &'a Path,
    pub password: Option<&'a Password>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Packing,
    Verifying,
}

#[derive(Debug)]
pub struct Packed {
    pub archived: u64,
    /// What tar could not read.
    pub complaints: Vec<String>,
}

/// Deletes the unfinished file, however this ends.
struct Partial(PathBuf);

impl Drop for Partial {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub fn partial_of(output: &Path) -> PathBuf {
    let mut name = output.as_os_str().to_owned();
    name.push(".parcial");
    name.into()
}

pub fn pack(job: &Job, stop: &AtomicBool, tell: &mut dyn FnMut(Step, u64)) -> Result<Packed> {
    let path = partial_of(job.output);
    // Never on top of something: another Mac could be writing there.
    let file = File::options().write(true).create_new(true).mode(0o600).open(&path).map_err(write_error)?;
    let partial = Partial(path);
    let (raw, complaints) = compress(job, file, stop, &mut |bytes| tell(Step::Packing, bytes))?;
    // tar leaves the rest of a folder when it cannot open one of its files, and says nothing of that.
    if let Some(line) = complaints.iter().find(|line| line.starts_with("Can't open") || line.starts_with("Couldn't open")) {
        return Err(AppError::new("unfinished", line.clone()));
    }
    let archived = verify(&partial.0, raw, job.password, stop, &mut |bytes| tell(Step::Verifying, bytes))?;
    if job.output.exists() {
        return Err(AppError::new("write", "the file already exists"));
    }
    std::fs::rename(&partial.0, job.output).map_err(write_error)?;
    Ok(Packed { archived, complaints })
}

/// tar reads names as patterns, one in each line.
pub fn literal(name: &str) -> String {
    let mut text = String::with_capacity(name.len());
    for character in name.chars() {
        if character == '\n' {
            text.push('?');
            continue;
        }
        if matches!(character, '*' | '?' | '[' | ']' | '\\') {
            text.push('\\');
        }
        text.push(character);
    }
    text
}

fn compress(job: &Job, file: File, stop: &AtomicBool, tell: &mut dyn FnMut(u64)) -> Result<(u64, Vec<String>)> {
    let mut tar = Command::new("/usr/bin/tar");
    tar.args(["-c", "-H", "-f", "-"]);
    for folder in job.excluded {
        tar.arg("--exclude").arg(format!("*/{folder}"));
    }
    // In a file: they can be too many for a command. `^` is the start of the path.
    let mut list = tempfile::NamedTempFile::new()?;
    if !job.left_out.is_empty() {
        for path in job.left_out {
            writeln!(list, "^{}", literal(path))?;
        }
        list.flush()?;
        tar.arg("-X").arg(list.path());
    }
    tar.arg("-C").arg(job.stage).arg("--").args(job.members);
    // An app opened from the Finder has no language, and tar would reject names with accents.
    tar.env("LC_ALL", "en_US.UTF-8").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = tar.spawn().map_err(|e| AppError::new("tar", e.to_string()))?;
    let (output, errors) = (child.stdout.take(), child.stderr.take());
    let (Some(output), Some(errors)) = (output, errors) else { return Err(AppError::new("tar", "no output")) };
    let child = Mutex::new(child);
    let ended = AtomicBool::new(false);

    std::thread::scope(|scope| {
        // tar can wait a long time for a file, such as one that is only in iCloud.
        scope.spawn(|| {
            while !ended.load(Ordering::Relaxed) {
                if stop.load(Ordering::Relaxed) {
                    let _ = lock(&child).kill();
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        let complaints = scope.spawn(|| read_complaints(errors));
        let result = copy(output, file, job.password, stop, tell);
        ended.store(true, Ordering::Relaxed);
        if result.is_err() {
            let _ = lock(&child).kill();
        }
        let status = lock(&child).wait()?;
        let mut complaints = complaints.join().unwrap_or_default();
        let (raw, complete) = result?;
        if !complete {
            return Err(AppError::new("tar", complaints.pop().unwrap_or_else(|| status.to_string())));
        }
        Ok((raw, complaints))
    })
}

pub fn lock(child: &Mutex<Child>) -> std::sync::MutexGuard<'_, Child> {
    child.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// How many zeros there are at the end, up to `END`, with those of the chunks before.
pub fn trailing_zeros(chunk: &[u8], before: usize) -> usize {
    let zeros = chunk.iter().rev().take(END).take_while(|byte| **byte == 0).count();
    if zeros == chunk.len() { (before + zeros).min(END) } else { zeros }
}

/// Returns how much tar sent, and whether it got to the end.
fn copy(
    mut from: impl Read,
    file: File,
    password: Option<&Password>,
    stop: &AtomicBool,
    tell: &mut dyn FnMut(u64),
) -> Result<(u64, bool)> {
    let mut archive = GzEncoder::new(Sink::new(file, password).map_err(write_error)?, Compression::default());
    let mut chunk = vec![0; CHUNK];
    let (mut raw, mut empty) = (0u64, 0usize);
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err(AppError::new("stopped", ""));
        }
        let count = match from.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(AppError::new("tar", error.to_string())),
        };
        let part = &chunk[..count];
        archive.write_all(part).map_err(write_error)?;
        empty = trailing_zeros(part, empty);
        raw += count as u64;
        tell(raw);
    }
    if stop.load(Ordering::Relaxed) {
        return Err(AppError::new("stopped", ""));
    }
    let file = archive.finish().and_then(Sink::finish).map_err(write_error)?;
    if let Err(error) = file.sync_all() {
        // Some servers cannot confirm it. Reading everything back does.
        let unsupported =
            [rustix::io::Errno::NOTSUP, rustix::io::Errno::INVAL, rustix::io::Errno::NOTTY, rustix::io::Errno::OPNOTSUPP];
        if !unsupported.iter().any(|code| error.raw_os_error() == Some(code.raw_os_error())) {
            return Err(write_error(error));
        }
    }
    Ok((raw, empty >= END))
}

/// Reads the archive again from the disk, not from memory. The checksum inside was computed with what tar sent.
fn verify(path: &Path, raw: u64, password: Option<&Password>, stop: &AtomicBool, tell: &mut dyn FnMut(u64)) -> Result<u64> {
    let broken = |e: std::io::Error| AppError::new("verify", e.to_string());
    let archived = path.metadata().map_err(broken)?.len();
    let start = || {
        let file = File::open(path)?;
        let _ = rustix::fs::fcntl_nocache(&file, true);
        Ok(file)
    };
    let opened = crypto::open(password.is_some(), password.map(std::slice::from_ref).unwrap_or_default(), start);
    let opened = opened.map_err(|error| AppError::new("verify", error.to_string()))?;
    let mut archive = GzDecoder::new(BufReader::with_capacity(CHUNK, opened));
    let mut chunk = vec![0; CHUNK];
    let mut count = 0u64;
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err(AppError::new("stopped", ""));
        }
        match archive.read(&mut chunk).map_err(broken)? {
            0 => break,
            more => count += more as u64,
        }
        tell(count);
    }
    // Nothing can come after it. With a password this also checks its end.
    if archive.get_mut().read(&mut chunk).map_err(broken)? != 0 {
        return Err(AppError::new("verify", "there is something after the end"));
    }
    if count != raw {
        return Err(AppError::new("verify", format!("{count} of {raw} bytes")));
    }
    Ok(archived)
}

pub fn read_complaints(errors: impl Read) -> Vec<String> {
    let mut found = Vec::new();
    let mut reader = BufReader::new(errors);
    let mut line = Vec::new();
    while reader.read_until(b'\n', &mut line).is_ok_and(|count| count > 0) {
        let text = String::from_utf8_lossy(&line);
        let text = text.trim().trim_start_matches("tar: ");
        // Sockets only make sense while the program that made them is open.
        let noise = text.is_empty() || text.starts_with("Error exit delayed") || text.contains("cannot archive socket")
            // It is gone, so nothing is missing.
            || text.contains("File removed before we read it");
        if !noise {
            found.push(text.to_owned());
        }
        line.clear();
    }
    found
}

fn write_error(error: std::io::Error) -> AppError {
    let code = match error.kind() {
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => "no_space",
        ErrorKind::FileTooLarge => "too_big",
        _ => "write",
    };
    AppError::new(code, error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn an_archive_that_tar_left_half_done_is_not_kept() {
        let folder = tempfile::tempdir().unwrap();
        let (stage, output) = (folder.path().join("stage"), folder.path().join("a.tar.gz"));
        std::fs::create_dir(&stage).unwrap();
        for name in ["a", "b", "c", "d"] {
            std::fs::write(stage.join(name), name).unwrap();
        }
        std::fs::set_permissions(stage.join("b"), std::fs::Permissions::from_mode(0o0)).unwrap();
        let (go, members) = (AtomicBool::new(false), ["./".to_owned()]);
        let job = |left_out| Job { stage: &stage, members: &members, excluded: &[], left_out, output: &output, password: None };
        assert_eq!(pack(&job(&[]), &go, &mut |_, _| {}).unwrap_err().code, "unfinished");
        assert!(!output.exists() && !partial_of(&output).exists());
    }

    fn quiet(_: u64) {}

    #[test]
    fn a_damaged_archive_does_not_pass() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.gz");
        let go = AtomicBool::new(false);
        let text: Vec<u8> = (0..300_000u32).flat_map(|n| n.wrapping_mul(2_654_435_761).to_le_bytes()).collect();
        let (raw, complete) = copy(&text[..], File::create(&path).unwrap(), None, &go, &mut quiet).unwrap();
        assert_eq!((raw, complete), (1_200_000, false));
        assert!(verify(&path, raw, None, &go, &mut quiet).is_ok());
        assert_eq!(verify(&path, raw + 1, None, &go, &mut quiet).unwrap_err().code, "verify");

        let good = std::fs::read(&path).unwrap();
        let mut flipped = good.clone();
        flipped[good.len() / 2] ^= 1;
        for bad in [&flipped[..], &good[..good.len() - 9], &good[..good.len() / 2], &[]] {
            std::fs::write(&path, bad).unwrap();
            assert_eq!(verify(&path, raw, None, &go, &mut quiet).unwrap_err().code, "verify");
        }
    }

    #[test]
    fn notices_whether_tar_got_to_the_end() {
        let folder = tempfile::tempdir().unwrap();
        let go = AtomicBool::new(false);
        for (zeros, complete) in [(END, true), (END - 1, false)] {
            let mut text = vec![7; 5000];
            text.extend(vec![0; zeros]);
            let file = File::create(folder.path().join("b.gz")).unwrap();
            // In small pieces, as a pipe can deliver it.
            struct Slow<'a>(&'a [u8]);
            impl Read for Slow<'_> {
                fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
                    self.0.read(&mut into[..300])
                }
            }
            assert_eq!(copy(Slow(&text), file, None, &go, &mut quiet).unwrap().1, complete);
        }
    }
}
