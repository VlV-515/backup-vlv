# Backup vlv

<p align="center">
  <img src="docs/images/app-icon.png" width="144" height="144" alt="Backup vlv app icon: a golden NAS with a blue, a green and a red drive">
</p>

<p align="center">
  <strong>Your backup, when you want it.</strong><br>
  A free and open source app that saves your Mac to your NAS or an external disk, and checks every file.
</p>

<p align="center">
  <a href="#get-backup-vlv"><strong>Get it</strong></a>
  ·
  <a href="#what-it-saves">What it saves</a>
  ·
  <a href="#restore">Restore</a>
  ·
  <a href="#privacy-and-safety">Privacy</a>
  ·
  <a href="https://sourceforge.net/projects/backup-vlv/">SourceForge</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-0.1.0-E6B450" alt="Version 0.1.0">
  <img src="https://img.shields.io/badge/macOS-13%2B-000000?logo=apple&logoColor=white" alt="macOS 13 or later">
  <img src="https://img.shields.io/badge/Rust-Tauri%202-DEA584?logo=rust&logoColor=white" alt="Built with Rust and Tauri 2">
  <img src="https://img.shields.io/badge/Telemetry-None-2D7FF9" alt="No telemetry">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-8A2BE2" alt="MIT License"></a>
</p>

![The sections to back up, with their sizes, and the NAS where they go](docs/images/ready.jpg)

Before a trip, before a big update, before giving your Mac away. Open Backup vlv, check what matters and press one button. When it says **verified**, it read the file back and it is there.

## Why Backup vlv?

- **It needs no space on your Mac.** It compresses straight into the NAS or the disk. There is no copy in between.
- **It checks what it saved.** Every archive is read back from the disk before it counts.
- **It tells the truth.** If a file could not be read, you see its path. A backup with something missing never says that it is complete.
- **It never replaces a backup.** A second one on the same day gets its own folder.
- **You are not locked in.** The backups are ordinary `.tar.gz` files, and each one carries a script that restores it without this app.
- **It leaves when you close it.** No icon in the menu bar and nothing running behind. For backups every hour you already have Time Machine.

![A backup running, with the progress of each section](docs/images/running.jpg)

## What it saves

| Section | Files |
| --- | --- |
| Desktop, Pictures, Documents, Music, Sites | The whole folder |
| Claude | Settings and conversations of Claude and Claude Code |
| SSH and GPG keys | `~/.ssh` and `~/.gnupg` |
| Brave | The whole profile, without its caches. Brave has to be closed |
| Configuration | `.zshrc`, `.gitconfig`, `.config`, terminal history and other settings, and a list of what Homebrew installed |

A section appears only if your Mac has it. The app remembers which ones you checked, and where you save.

## Restore

Restoring inside the app comes in the next version. Until then, every backup has `respaldo-mac.sh`, which speaks Spanish. This restores everything into another folder, without touching yours:

```sh
cd /Volumes/nas/backups/27DIC2026
./respaldo-mac.sh restaurar . --destino ~/Restored
```

Without `--destino` it puts everything in its place, and keeps what was there under another name. With `--dry-run` it only tells what it would do.

Brave encrypts passwords and cookies with a key of each Mac, so on another Mac they cannot be read.

## Get Backup vlv

There is no download yet. To build it you need the Xcode Command Line Tools, Node.js 22 or later and Rust:

```sh
git clone https://github.com/VlV-515/backup-vlv.git
cd backup-vlv
npm install
./scripts/package-app.sh
ditto "dist/Backup vlv.app" "/Applications/Backup vlv.app"
```

macOS protects Pictures, Music and other folders. The first time, the app explains how to give it **Full Disk Access**, so that nothing is missing.

## Privacy and safety

- No account, no telemetry and no network use, except your own NAS.
- **The archives are not encrypted yet.** They can have keys, sessions and history. Save them only where you trust.
- The app never changes or deletes your files.

## Develop

`npm run dev` opens the interface in a browser with fictional data, and `npm run app` opens the real app over a fictional home. See [docs/commands.md](docs/commands.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## License

[MIT](LICENSE) © 2026 VlV
