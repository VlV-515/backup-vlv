//! Which home folder the app works on. `BACKUP_HOME` points everything to a fictional one.

use crate::error::{AppError, Result};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Place {
    /// Without symlinks.
    pub home: PathBuf,
    pub fictional: bool,
}

impl Place {
    /// Development builds never work on the real home.
    pub fn current() -> Result<Self> {
        let real = std::env::home_dir().ok_or_else(|| AppError::new("io", "no home folder"))?.canonicalize()?;
        let Some(chosen) = std::env::var_os("BACKUP_HOME") else {
            if cfg!(debug_assertions) {
                return Err(AppError::new("io", "development builds need BACKUP_HOME with a fictional home folder"));
            }
            return Ok(Self { home: real, fictional: false });
        };
        let place = Self::fictional(Path::new(&chosen))?;
        if real.starts_with(&place.home) {
            return Err(AppError::new("io", "BACKUP_HOME is not a fictional home folder"));
        }
        Ok(place)
    }

    pub fn fictional(home: &Path) -> Result<Self> {
        Ok(Self { home: home.canonicalize()?, fictional: true })
    }

    pub fn data(&self) -> PathBuf {
        self.home.join("Library/Application Support/BackupVLv")
    }

    /// `~/Downloads` instead of the full path, and `nas › backups` for another disk.
    pub fn show(&self, path: &Path) -> String {
        if let Ok(rest) = path.strip_prefix("/Volumes") {
            return rest.iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join(" › ");
        }
        match path.strip_prefix(&self.home) {
            Ok(rest) if rest.as_os_str().is_empty() => "~".into(),
            Ok(rest) => format!("~/{}", rest.display()),
            Err(_) => path.display().to_string(),
        }
    }

    /// macOS does not say whether the app has Full Disk Access, so it tries to open what needs it.
    pub fn has_full_access(&self) -> bool {
        if self.fictional {
            // It has everything, unless a test closes its Trash.
            let trash = std::fs::read_dir(self.home.join(".Trash"));
            return !trash.is_err_and(|error| error.kind() == std::io::ErrorKind::PermissionDenied);
        }
        let own = [".Trash", "Library/Safari"].map(|path| self.home.join(path));
        let shared = [PathBuf::from("/Library/Application Support/com.apple.TCC/TCC.db")];
        own.iter().chain(&shared).any(|path| std::fs::File::open(path).is_ok())
    }
}
