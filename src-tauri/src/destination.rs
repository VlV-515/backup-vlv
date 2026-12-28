//! Where backups go: a folder of a NAS, an external disk or this Mac.

use crate::error::{AppError, Result};
use crate::place::Place;
use crate::sections::Section;
use serde::{Deserialize, Serialize};
use std::ffi::c_char;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Network,
    External,
    Mac,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Destination {
    pub path: PathBuf,
    /// Where its disk is mounted. Without this, a NAS that is off could leave an ordinary folder
    /// with the same path, and the backup would fill this Mac.
    pub mount: PathBuf,
    pub kind: Kind,
    /// Address that Finder uses to connect to the NAS.
    pub address: Option<String>,
}

/// What the interface shows.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DestinationView {
    pub name: String,
    pub kind: Kind,
    pub connected: bool,
    pub free: Option<u64>,
    pub can_connect: bool,
}

struct Disk {
    mount: PathBuf,
    from: String,
    format: String,
    free: u64,
}

fn disk_of(path: &Path) -> Result<Disk> {
    let text = |chars: &[c_char]| {
        let bytes: Vec<u8> = chars.iter().take_while(|c| **c != 0).map(|c| c.cast_unsigned()).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    };
    let found = rustix::fs::statfs(path)?;
    Ok(Disk {
        mount: text(&found.f_mntonname).into(),
        from: text(&found.f_mntfromname),
        format: text(&found.f_fstypename),
        free: found.f_bavail * u64::from(found.f_bsize),
    })
}

/// `//sam@nas/share` of a mounted folder, as an address that macOS can open.
fn address(format: &str, from: &str) -> Option<String> {
    let scheme = match format {
        "smbfs" => "smb",
        "afpfs" => "afp",
        _ => return None,
    };
    let rest = from.strip_prefix("//").filter(|rest| !rest.is_empty())?;
    Some(format!("{scheme}://{rest}"))
}

/// Checks a folder that the user chose.
pub fn choose(place: &Place, folder: &Path, sections: &[&Section]) -> Result<Destination> {
    let path = folder.canonicalize()?;
    check_outside(place, &path, sections)?;
    let disk = disk_of(&path)?;
    // Deleted right away. Some disks can only be read, such as those of Windows.
    tempfile::Builder::new().prefix(".backup-vlv-").tempfile_in(&path).map_err(|e| AppError::new("read_only", e.to_string()))?;
    let kind = match disk.format.as_str() {
        "smbfs" | "afpfs" | "nfs" | "webdav" => Kind::Network,
        _ if disk.mount.starts_with("/Volumes") => Kind::External,
        _ => Kind::Mac,
    };
    Ok(Destination { path, mount: disk.mount, kind, address: address(&disk.format, &disk.from) })
}

/// A backup inside a folder that is backed up would contain itself.
pub fn check_outside(place: &Place, path: &Path, sections: &[&Section]) -> Result<()> {
    let sources =
        sections.iter().flat_map(|section| section.items).filter_map(|(from, _)| place.home.join(from).canonicalize().ok());
    match sources.into_iter().find(|source| path.starts_with(source)) {
        Some(source) => Err(AppError::new("inside_source", place.show(&source))),
        None => Ok(()),
    }
}

impl Destination {
    pub fn is_connected(&self) -> bool {
        self.path.is_dir() && disk_of(&self.path).is_ok_and(|disk| disk.mount == self.mount)
    }

    pub fn view(&self, place: &Place) -> DestinationView {
        let connected = self.is_connected();
        DestinationView {
            name: place.show(&self.path),
            kind: self.kind,
            connected,
            free: connected.then(|| disk_of(&self.path).ok()).flatten().map(|disk| disk.free),
            can_connect: self.address.is_some(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_how_to_connect_again() {
        assert_eq!(address("smbfs", "//sam@nas.local/backups"), Some("smb://sam@nas.local/backups".into()));
        assert_eq!(address("apfs", "/dev/disk4s1"), None);
        assert_eq!(address("smbfs", "//"), None);
    }

    #[test]
    fn never_inside_what_it_backs_up() {
        let home = tempfile::tempdir().unwrap();
        for folder in ["Documents/old", "Backups"] {
            std::fs::create_dir_all(home.path().join(folder)).unwrap();
        }
        let place = Place::fictional(home.path()).unwrap();
        let sections: Vec<_> = crate::sections::SECTIONS.iter().collect();
        assert_eq!(choose(&place, &place.home.join("Documents/old"), &sections).unwrap_err().code, "inside_source");
        let good = choose(&place, &place.home.join("Backups"), &sections).unwrap();
        assert!(good.is_connected());
        assert_eq!(good.view(&place).name, "~/Backups");
        assert_eq!(std::fs::read_dir(&good.path).unwrap().count(), 0);
        // Same path, another disk: the NAS is off and something left a folder in its place.
        assert!(!Destination { mount: "/Volumes/nas".into(), ..good.clone() }.is_connected());
        std::fs::remove_dir(&good.path).unwrap();
        assert!(!good.is_connected());
    }
}
