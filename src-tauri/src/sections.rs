//! What can be backed up. The names of files and folders are the same as those of `rescue/respaldo-mac.sh`,
//! which restores these backups: do not change them.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashMap;
use std::path::{Component, Path};
use std::sync::{Mutex, PoisonError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Id {
    Claude,
    Ssh,
    Gpg,
    Tauri,
    Desktop,
    Brave,
    Pictures,
    Documents,
    Music,
    Sites,
    Home,
    /// A folder that the user added: its path in the home folder.
    Own(&'static str),
}

const NAMES: [(Id, &str); 11] = [
    (Id::Claude, "claude"),
    (Id::Ssh, "ssh"),
    (Id::Gpg, "gpg"),
    (Id::Tauri, "tauri"),
    (Id::Desktop, "desktop"),
    (Id::Brave, "brave"),
    (Id::Pictures, "pictures"),
    (Id::Documents, "documents"),
    (Id::Music, "music"),
    (Id::Sites, "sites"),
    (Id::Home, "home"),
];
const OWN: &str = "own:";
/// Start of the archives of own folders. The script knows it too.
const OWN_NAME: &str = "Carpeta-";
/// Takes the place of `/` in the name of an archive.
const SLASH: &str = "›";

impl Serialize for Id {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Own(path) => serializer.collect_str(&format_args!("{OWN}{path}")),
            other => serializer.serialize_str(NAMES.iter().find(|(id, _)| id == other).map_or("", |(_, name)| name)),
        }
    }
}

impl<'de> Deserialize<'de> for Id {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let known = NAMES.iter().find(|(_, name)| *name == text).map(|(id, _)| *id);
        let id = known.or_else(|| text.strip_prefix(OWN).and_then(Self::own));
        id.ok_or_else(|| serde::de::Error::custom(format!("unknown section {text}")))
    }
}

/// The sections of own folders. They live as long as the app: there are few, and so an `Id` is easy to copy.
static OWNED: Mutex<Option<HashMap<String, &'static Section>>> = Mutex::new(None);

impl Id {
    /// `None` if the path could not be the name of an archive, or would leave the home folder.
    pub fn own(path: &str) -> Option<Self> {
        let clean = !path.is_empty() && Path::new(path).components().all(|part| matches!(part, Component::Normal(_)));
        let plain = !path.contains([SLASH.chars().next()?, '|', '\\']) && !path.contains(char::is_control);
        let tidy = !path.ends_with('/') && !path.contains("//") && !path.contains("/./");
        if !clean || !plain || !tidy || path.len() + path.matches('/').count() * 2 > 200 {
            return None;
        }
        let mut owned = OWNED.lock().unwrap_or_else(PoisonError::into_inner);
        let owned = owned.get_or_insert_default();
        if let Some(section) = owned.get(path) {
            return Some(section.id);
        }
        let text: &'static str = Box::leak(path.to_owned().into_boxed_str());
        let name = Box::leak(format!("{OWN_NAME}{}", path.replace('/', SLASH)).into_boxed_str());
        let section = Section { id: Self::Own(text), name, items: Box::leak(Box::new([(text, text)])), excluded: &[] };
        owned.insert(path.to_owned(), Box::leak(Box::new(section)));
        Some(Self::Own(text))
    }

    /// From the name of an archive, without its date: `Carpeta-Work›Movies`.
    pub fn from_name(name: &str) -> Option<Self> {
        if let Some(path) = name.strip_prefix(OWN_NAME) {
            return Self::own(&path.replace(SLASH, "/"));
        }
        SECTIONS.iter().find(|section| section.name == name).map(|section| section.id)
    }

    pub fn section(self) -> &'static Section {
        let own = || match self {
            Self::Own(path) => OWNED.lock().unwrap_or_else(PoisonError::into_inner).as_ref()?.get(path).copied(),
            _ => None,
        };
        // Every `Own` was made by `own`, so it is always there.
        SECTIONS.iter().find(|section| section.id == self).or_else(own).unwrap_or(&SECTIONS[0])
    }

    /// Where the user can have projects of code.
    fn has_projects(self) -> bool {
        matches!(self, Self::Desktop | Self::Documents | Self::Sites | Self::Own(_))
    }
}

pub struct Section {
    pub id: Id,
    /// Start of the archive name: `Sites-27DIC2026.tar.gz`.
    pub name: &'static str,
    /// Path in the home folder, and where it goes inside the archive.
    pub items: &'static [(&'static str, &'static str)],
    /// Folders that are left out, at any depth.
    pub excluded: &'static [&'static str],
}

const BRAVE_CACHES: &[&str] = &[
    "Cache",
    "Code Cache",
    "GPUCache",
    "DawnWebGPUCache",
    "DawnGraphiteCache",
    "GrShaderCache",
    "GraphiteDawnCache",
    "ShaderCache",
    "Service Worker/CacheStorage",
    "Service Worker/ScriptCache",
    "component_crx_cache",
    "extensions_crx_cache",
    "Crashpad",
    "BrowserMetrics",
    "Safe Browsing",
    "optimization_guide_model_store",
];

const fn plain(id: Id, name: &'static str, items: &'static [(&'static str, &'static str)]) -> Section {
    Section { id, name, items, excluded: &[] }
}

pub const SECTIONS: &[Section] = &[
    plain(
        Id::Claude,
        "Claudio",
        &[
            (".claude", ".claude"),
            (".claude.json", ".claude.json"),
            ("Library/Application Support/Claude", "ApplicationSupport/Claude"),
        ],
    ),
    plain(Id::Ssh, "SSH", &[(".ssh", ".ssh")]),
    plain(Id::Gpg, "GPG", &[(".gnupg", ".gnupg")]),
    plain(Id::Tauri, "Tauri", &[(".tauri", ".tauri")]),
    plain(Id::Desktop, "Desktop", &[("Desktop", "Desktop")]),
    Section {
        id: Id::Brave,
        name: "Brave",
        items: &[("Library/Application Support/BraveSoftware/Brave-Browser", "BraveSoftware/Brave-Browser")],
        excluded: BRAVE_CACHES,
    },
    plain(Id::Pictures, "Pictures", &[("Pictures", "Pictures")]),
    plain(Id::Documents, "Documents", &[("Documents", "Documents")]),
    plain(Id::Music, "Music", &[("Music", "Music")]),
    plain(Id::Sites, "Sites", &[("Sites", "Sites")]),
    // This one also carries a Brewfile, made during the backup.
    plain(
        Id::Home,
        "home",
        &[
            (".zshrc", ".zshrc"),
            (".gitconfig", ".gitconfig"),
            (".zprofile", ".zprofile"),
            (".zshenv", ".zshenv"),
            (".gitignore_global", ".gitignore_global"),
            (".vimrc", ".vimrc"),
            (".tmux.conf", ".tmux.conf"),
            (".zsh_history", ".zsh_history"),
            (".oh-my-zsh/custom", ".oh-my-zsh/custom"),
            (".config", ".config"),
        ],
    ),
];

impl Section {
    /// Whether this Mac has anything of it. What cannot be read counts: the user has to know.
    pub fn is_here(&self, home: &Path) -> bool {
        self.items.iter().any(|(from, _)| home.join(from).symlink_metadata().is_ok())
    }

    /// What a command can download or build again. A folder that only has the same name stays.
    pub fn can_be_rebuilt(&self, folder: &Path) -> bool {
        let next_to = |file: &str| folder.parent().is_some_and(|parent| parent.join(file).is_file());
        let name = folder.file_name().unwrap_or_default();
        self.id.has_projects() && (name == "node_modules" && next_to("package.json") || name == "target" && next_to("Cargo.toml"))
    }

    pub fn leaves_out(&self, path: &Path) -> bool {
        self.excluded.iter().any(|folder| path.ends_with(folder))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_folders_have_a_name_that_says_where_they_go() {
        let id = Id::own("Work/Películas 2026").unwrap();
        assert_eq!(id.section().name, "Carpeta-Work›Películas 2026");
        assert_eq!(Id::from_name(id.section().name), Some(id));
        assert_eq!(serde_json::to_string(&id).unwrap(), "\"own:Work/Películas 2026\"");
        assert_eq!(serde_json::from_str::<Id>("\"own:Work/Películas 2026\"").unwrap(), id);
        assert_eq!(serde_json::from_str::<Id>("\"ssh\"").unwrap(), Id::Ssh);
        for wrong in ["", "/etc", "../other", "a/../../b", "a/", "a//b", "a›b", "a|b", &"x".repeat(250)] {
            assert_eq!(Id::own(wrong), None, "{wrong}");
        }
        assert!(serde_json::from_str::<Id>("\"own:../x\"").is_err());
    }
}
