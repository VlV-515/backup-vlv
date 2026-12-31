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
  <img src="https://img.shields.io/badge/version-1.2.0-E6B450" alt="Version 1.2.0">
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
- **You are not locked in.** The backups are ordinary `.tar.gz` files, and each one carries a copy of this app to restore it on another Mac.
- **It leaves when you close it.** No icon in the menu bar and nothing running behind. For backups every hour you already have Time Machine.

![A backup running, with the progress of each section](docs/images/running.jpg)

## What it saves

| Section | Files |
| --- | --- |
| Desktop, Pictures, Documents, Music, Sites | The whole folder |
| Claude | Settings and conversations of Claude and Claude Code |
| SSH and GPG keys | `~/.ssh` and `~/.gnupg` |
| Tauri keys | `~/.tauri` |
| Brave | The whole profile, without its caches. Brave has to be closed |
| Configuration | `.zshrc`, `.gitconfig`, `.config`, terminal history and other settings, and a list of what Homebrew installed |

**Add a folder** saves any other one of your home folder. In Settings you can leave out `node_modules` and `target`, which your projects can download or build again.

**Protect with a password**, in Settings, encrypts every new backup. Your Mac remembers the password in its Keychain, so it only asks for it on another Mac. If you lose it, nobody can open those backups. The names of the sections and of your own folders can still be read.

A section appears only if your Mac has it. The app remembers which ones you checked, and where you save.

## Restore

Open **Restore**, choose what you want back and press the button. Before anything changes, the app shows what is already there.

- **Replace** sets aside what you have, with `.antes-` and the date in its name. **Merge** adds what is missing and updates what is older. Neither deletes anything.
- **Only check** reads the backup whole and changes nothing.
- **Choose files** opens a section, so you can search and bring back a single file or folder.
- **Another folder** leaves your home folder alone.
- Each archive is unpacked and checked before it takes its place. If it is damaged, or you cancel, that section stays as it was. For a while it needs space for both copies.
- SSH, GPG and Tauri keys get back the permissions that they need.

![Three sections of a backup chosen to be restored](docs/images/restore.jpg)

**On a new Mac**, every backup has `Backup vlv.app.zip`, a copy of the app. Open it, open the app, and in **Restore** look in the folder of your backups.

**My backups** shows all of them, also those of the script that came before this app, and a history of what the app did.

**Clean up** finds the backups that you no longer need to have the last copies of every section, and moves them to the Trash after you confirm. The only copy of something is never in that list. Most NAS have no Trash: there the app deletes nothing, and shows you the backup in Finder.

Brave encrypts passwords and cookies with a key of each Mac, so on another Mac they cannot be read.

Without the app, the archives open with a double click. [`rescue/respaldo-mac.sh`](rescue/respaldo-mac.sh), in Spanish, also restores them from Terminal.

## Get Backup vlv

You need macOS 13 or later. The download is for Macs with Apple silicon; on an Intel Mac, build it.

1. Download the zip of the [latest release](https://github.com/VlV-515/backup-vlv/releases/latest) and open it.
2. Move `Backup vlv.app` to **Applications** and open it.
3. It is signed locally and not notarized by Apple, so macOS stops it the first time. Go to **System Settings > Privacy & Security**, scroll down and choose **Open Anyway**.

macOS protects Pictures, Music and other folders. The first time, the app explains how to give it **Full Disk Access**, so that nothing is missing.

### Build it

You need the Xcode Command Line Tools, Node.js 22 or later and Rust:

```sh
git clone https://github.com/VlV-515/backup-vlv.git
cd backup-vlv
npm install
./scripts/package-app.sh
ditto "dist/Backup vlv.app" "/Applications/Backup vlv.app"
```

## Updates

On opening, and every 6 hours while it is open, the app asks GitHub for the last release. When there is a new one, a button appears above **Settings**. Nothing is downloaded or installed until you choose **Update and restart**, never during a backup or a restoration, and only versions signed by the author are accepted.

You can turn the search off in **Settings**, and still use **Check now**. Version 1.0.0 does not have this: install 1.1.0 by hand.

## Privacy and safety

- No account and no telemetry. Your files only go to the place that you choose.
- Apart from your NAS, the app only connects to its releases on GitHub, to look for [updates](#updates) and download the one you accept. It sends nothing about you, your files or your backups, though GitHub sees your IP address, like any site. You can turn it off.
- **Without a password, the archives are not encrypted.** They can have keys, sessions and history: use a password, or save them only where you trust.
- The app never deletes your files. It only changes them when you restore, and keeps what was there.

## Develop

`npm run dev` opens the interface in a browser with fictional data, and `npm run app` opens the real app over a fictional home. See [docs/commands.md](docs/commands.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## License

[MIT](LICENSE) © 2026 VlV
