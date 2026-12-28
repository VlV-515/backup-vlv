//! How much a section takes, without following symlinks and counting each hard link once.

use crate::sections::Section;
use std::collections::HashSet;
use std::io::ErrorKind;
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Size {
    pub bytes: u64,
    /// What tar will send: every file has a header and is rounded up.
    pub weight: u64,
    /// macOS did not let the app open something that the section needs.
    pub denied: bool,
    /// These stay out, and the report says which: tar would leave everything that comes after them.
    pub unreadable: Vec<PathBuf>,
    pub sockets: usize,
    /// What the user chose to leave out because it can be built again.
    pub rebuildable: Vec<PathBuf>,
    /// Whether it was measured without that.
    pub skips: bool,
}

pub fn measure(home: &Path, section: &Section, skips: bool, stop: &AtomicBool) -> Size {
    let mut size = Size { skips, ..Size::default() };
    let mut seen = HashSet::new();
    for (from, _) in section.items {
        let root = home.join(from);
        // The item itself can be a symlink, and then what it points to is backed up.
        let Ok(about) = root.metadata() else {
            // It points to something that is not there now, such as another disk.
            if root.symlink_metadata().is_ok() {
                size.unreadable.push(root);
            }
            continue;
        };
        if !about.is_dir() {
            size.add(about.len());
            size.denied |= is_denied(std::fs::File::open(&root));
            size.check(root);
            continue;
        }
        size.denied |= is_denied(std::fs::read_dir(&root));
        let mut folders = vec![root];
        while let Some(folder) = folders.pop() {
            size.add(0);
            let Ok(entries) = std::fs::read_dir(&folder) else {
                size.unreadable.push(folder);
                continue;
            };
            for entry in entries.flatten() {
                if stop.load(Ordering::Relaxed) {
                    return size;
                }
                let path = entry.path();
                let Ok(about) = entry.metadata() else { continue };
                if section.leaves_out(&path) {
                    continue;
                }
                if skips && about.is_dir() && section.can_be_rebuilt(&path) {
                    size.rebuildable.push(path);
                } else if about.is_dir() {
                    folders.push(path);
                } else if about.nlink() > 1 && !seen.insert((about.dev(), about.ino())) || about.is_symlink() {
                    size.add(0);
                } else if about.file_type().is_socket() {
                    size.sockets += 1;
                } else {
                    size.add(about.len());
                    if about.is_file() {
                        size.check(path);
                    }
                }
            }
        }
    }
    size
}

fn is_denied<T>(opened: std::io::Result<T>) -> bool {
    opened.is_err_and(|error| error.kind() == ErrorKind::PermissionDenied)
}

impl Size {
    fn check(&mut self, file: PathBuf) {
        // Only opening it tells: macOS also protects files whose permissions look fine.
        if std::fs::File::open(&file).is_err_and(|error| error.kind() != ErrorKind::NotFound) {
            self.unreadable.push(file);
        }
    }

    fn add(&mut self, bytes: u64) {
        self.bytes += bytes;
        self.weight += 512 + bytes.next_multiple_of(512);
    }
}
