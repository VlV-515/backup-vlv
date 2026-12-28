//! Puts what was unpacked in its place. What was there is never deleted: it stays next to it, as `Sites.antes-…`.

use crate::error::{AppError, Result};
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

fn is_there(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

/// A real folder, not a symlink to one.
fn is_folder(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|about| about.is_dir())
}

/// A name that nothing has, for what was there before.
fn aside(at: &Path, stamp: &str) -> PathBuf {
    let base = format!("{}.antes-{stamp}", at.display());
    let mut path = PathBuf::from(&base);
    let mut number = 2;
    while is_there(&path) {
        path = PathBuf::from(format!("{base}-{number}"));
        number += 1;
    }
    path
}

/// Moves one thing where there is nothing.
fn shift(from: &Path, to: &Path) -> std::io::Result<()> {
    if is_there(to) {
        return Err(ErrorKind::AlreadyExists.into());
    }
    match std::fs::rename(from, to) {
        // The place is a symlink to another disk.
        Err(error) if error.kind() == ErrorKind::CrossesDevices => {
            let copied = Command::new("/bin/cp").arg("-pPR").arg(from).arg(to).output()?;
            if copied.status.success() {
                Ok(())
            } else {
                Err(std::io::Error::other(String::from_utf8_lossy(&copied.stderr).trim().to_owned()))
            }
        }
        other => other,
    }
}

fn names(folder: &Path) -> std::io::Result<Vec<std::ffi::OsString>> {
    std::fs::read_dir(folder)?.map(|entry| entry.map(|entry| entry.file_name())).collect()
}

/// Moves everything inside a folder, or nothing.
fn shift_inside(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut done = Vec::new();
    for name in names(from)? {
        if let Err(error) = shift(&from.join(&name), &to.join(&name)) {
            for name in done {
                let _ = std::fs::rename(to.join(&name), from.join(&name));
            }
            return Err(error);
        }
        done.push(name);
    }
    Ok(())
}

fn failed(error: std::io::Error) -> AppError {
    let code = match error.kind() {
        ErrorKind::PermissionDenied => "denied",
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => "no_space",
        _ => "write",
    };
    AppError::new(code, error.to_string())
}

/// Returns where it left what was there. If it fails, everything is as it was.
pub fn replace(new: &Path, at: &Path, stamp: &str) -> Result<Option<PathBuf>> {
    if let Some(parent) = at.parent() {
        std::fs::create_dir_all(parent).map_err(failed)?;
    }
    if !is_there(at) {
        shift(new, at).map_err(failed)?;
        return Ok(None);
    }
    let old = aside(at, stamp);
    match std::fs::rename(at, &old) {
        Ok(()) => match shift(new, at) {
            Ok(()) => Ok(Some(old)),
            Err(error) => {
                if !is_there(at) {
                    let _ = std::fs::rename(&old, at);
                }
                Err(failed(error))
            }
        },
        // macOS does not let anyone move Desktop, Documents, Pictures or Music. What is inside can move.
        Err(error) if error.kind() == ErrorKind::PermissionDenied && is_folder(at) && is_folder(new) => {
            std::fs::create_dir(&old).map_err(failed)?;
            if let Err(error) = shift_inside(at, &old) {
                let _ = std::fs::remove_dir(&old);
                return Err(failed(error));
            }
            if let Err(error) = shift_inside(new, at) {
                if shift_inside(&old, at).is_ok() {
                    let _ = std::fs::remove_dir(&old);
                }
                return Err(failed(error));
            }
            Ok(Some(old))
        }
        Err(error) => Err(failed(error)),
    }
}

#[derive(Debug, Default)]
pub struct Merged {
    /// Where it left the older versions of what it updated.
    pub old: Option<PathBuf>,
    /// What stayed as it was because one is a folder and the other is not, or could not be written.
    pub stayed: Vec<PathBuf>,
}

/// Adds what is missing and updates what is older. Newer files stay.
/// If it fails in the middle, `merged` says what it did.
pub fn merge(new: &Path, at: &Path, stamp: &str, merged: &mut Merged) -> Result<()> {
    if let Some(parent) = at.parent() {
        std::fs::create_dir_all(parent).map_err(failed)?;
    }
    // If the place is a symlink to a folder of another disk, what was there stays on that disk.
    let real = if new.is_dir() && at.is_dir() { at.canonicalize().map_err(failed)? } else { at.to_path_buf() };
    let old = aside(&real, stamp);
    let done = join(new, at, &old, merged);
    merged.old = is_there(&old).then_some(old);
    done
}

fn join(new: &Path, at: &Path, old: &Path, merged: &mut Merged) -> Result<()> {
    if !is_there(at) {
        return match shift(new, at) {
            Err(error) if failed_alone(&error) => {
                merged.stayed.push(at.to_path_buf());
                Ok(())
            }
            other => other.map_err(failed),
        };
    }
    // The place can be a symlink to a folder of another disk.
    if is_folder(new) && at.is_dir() {
        for name in names(new).map_err(failed)? {
            join(&new.join(&name), &at.join(&name), &old.join(&name), merged)?;
        }
        return Ok(());
    }
    if is_folder(new) || is_folder(at) {
        merged.stayed.push(at.to_path_buf());
        return Ok(());
    }
    let time = |path: &Path| path.symlink_metadata().and_then(|about| about.modified());
    if time(new).map_err(failed)? <= time(at).map_err(failed)? {
        return Ok(());
    }
    if let Some(parent) = old.parent() {
        std::fs::create_dir_all(parent).map_err(failed)?;
    }
    // Never a copy: it would stay in both places.
    if let Err(error) = std::fs::rename(at, old) {
        if failed_alone(&error) || error.kind() == ErrorKind::CrossesDevices {
            merged.stayed.push(at.to_path_buf());
            return Ok(());
        }
        return Err(failed(error));
    }
    shift(new, at).map_err(|error| {
        let _ = std::fs::rename(old, at);
        failed(error)
    })
}

/// The rest can continue.
fn failed_alone(error: &std::io::Error) -> bool {
    error.kind() == ErrorKind::PermissionDenied
}

/// Keys that others can read do not work: only for their owner.
pub fn protect(path: &Path) {
    let Ok(about) = path.symlink_metadata() else { return };
    if about.is_symlink() {
        return;
    }
    let is_public = path.extension().is_some_and(|extension| extension == "pub");
    let mode = if about.is_dir() {
        0o700
    } else if is_public {
        0o644
    } else {
        0o600
    };
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
    if about.is_dir() {
        for name in names(path).unwrap_or_default() {
            protect(&path.join(name));
        }
    }
}

/// Only its owner enters.
pub fn close(folder: &Path) {
    if is_folder(folder) {
        let _ = std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700));
    }
}

/// Removes the protection of macOS from an unpacked folder, or it could not be moved.
pub fn free(path: &Path) {
    let _ = Command::new("/bin/chmod").arg("-N").arg(path).output();
}

/// Deletes a folder where the app unpacked, also what is protected in it.
pub fn discard(folder: &Path) {
    if std::fs::remove_dir_all(folder).is_ok() || !folder.exists() {
        return;
    }
    let _ = Command::new("/usr/bin/chflags").args(["-R", "nouchg"]).arg(folder).output();
    let _ = Command::new("/bin/chmod").args(["-R", "-N"]).arg(folder).output();
    let _ = Command::new("/bin/chmod").args(["-R", "u+rwX"]).arg(folder).output();
    let _ = std::fs::remove_dir_all(folder);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{Duration, SystemTime};

    fn put(path: PathBuf, text: &str, age: u64) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        fs::File::open(path).unwrap().set_modified(SystemTime::now() - Duration::from_secs(age)).unwrap();
    }

    fn text(path: PathBuf) -> String {
        fs::read_to_string(path).unwrap()
    }

    /// As macOS does with Documents.
    fn guard(folder: &Path) {
        assert!(Command::new("/bin/chmod").args(["+a", "everyone deny delete"]).arg(folder).status().unwrap().success());
    }

    #[test]
    fn replaces_and_keeps_the_previous_one_also_if_macos_protects_it() {
        for guarded in [false, true] {
            let folder = tempfile::tempdir().unwrap();
            let (new, at) = (folder.path().join("new"), folder.path().join("Documents"));
            put(new.join("a"), "from the backup", 0);
            put(at.join("a"), "mine", 0);
            put(at.join(".hidden"), "mine", 0);
            if guarded {
                guard(&at);
                guard(&new);
                free(&new);
            }
            let old = replace(&new, &at, "1").unwrap().unwrap();
            assert_eq!(old.file_name().unwrap(), "Documents.antes-1");
            assert_eq!(
                (text(at.join("a")), text(old.join("a")), text(old.join(".hidden"))),
                ("from the backup".into(), "mine".into(), "mine".into())
            );
            assert!(!at.join(".hidden").exists());

            // Again in the same second: nothing is lost either.
            put(new.join("b"), "second", 0);
            assert_eq!(replace(&new, &at, "1").unwrap().unwrap().file_name().unwrap(), "Documents.antes-1-2");
            free(&at);
        }
    }

    #[test]
    fn a_failure_leaves_everything_as_it_was() {
        let folder = tempfile::tempdir().unwrap();
        let at = folder.path().join("Sites");
        put(at.join("a"), "mine", 0);
        assert!(replace(&folder.path().join("nothing"), &at, "1").is_err());
        guard(&at);
        // What is inside is protected too, so it cannot move.
        fs::create_dir(at.join("z")).unwrap();
        guard(&at.join("z"));
        put(folder.path().join("new/a"), "x", 0);
        assert!(replace(&folder.path().join("new"), &at, "1").is_err());
        assert_eq!(text(at.join("a")), "mine");
        assert!(at.join("z").is_dir());
        free(&at.join("z"));
        free(&at);
        assert_eq!(names(folder.path()).unwrap().len(), 2);
    }

    #[test]
    fn merging_adds_and_updates_but_never_loses() {
        let folder = tempfile::tempdir().unwrap();
        let (new, at) = (folder.path().join("new"), folder.path().join("Documents"));
        for (name, mine, theirs) in [("newer", 10, 100), ("older", 100, 10)] {
            put(at.join("deep").join(name), "mine", mine);
            put(new.join("deep").join(name), "backup", theirs);
        }
        put(at.join("only mine"), "mine", 0);
        put(new.join("deep/missing"), "backup", 0);
        put(at.join("clash"), "mine", 100);
        put(new.join("clash/file"), "backup", 0);
        guard(&at);
        let mut merged = Merged::default();
        merge(&new, &at, "1", &mut merged).unwrap();
        free(&at);
        let read = |name: &str| text(at.join(name));
        assert_eq!([read("deep/newer"), read("deep/older"), read("deep/missing")], ["mine", "backup", "backup"]);
        assert_eq!([read("only mine"), read("clash")], ["mine", "mine"]);
        assert_eq!(merged.stayed, [at.join("clash")]);
        assert_eq!(text(merged.old.unwrap().join("deep/older")), "mine");
    }

    #[test]
    fn keys_end_only_for_their_owner() {
        let folder = tempfile::tempdir().unwrap();
        let keys = folder.path().join(".ssh");
        put(keys.join("id_ed25519"), "x", 0);
        put(keys.join("id_ed25519.pub"), "x", 0);
        protect(&keys);
        let mode = |path: &Path| path.metadata().unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&keys), mode(&keys.join("id_ed25519")), mode(&keys.join("id_ed25519.pub"))), (0o700, 0o600, 0o644));
    }
}
