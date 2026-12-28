//! What can be backed up. The names of files and folders are the same as those of `rescue/respaldo-mac.sh`,
//! which restores these backups: do not change them.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Id {
    Claude,
    Ssh,
    Gpg,
    Desktop,
    Brave,
    Pictures,
    Documents,
    Music,
    Sites,
    Home,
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

    pub fn leaves_out(&self, path: &Path) -> bool {
        self.excluded.iter().any(|folder| path.ends_with(folder))
    }
}
