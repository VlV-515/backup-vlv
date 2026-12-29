# Architecture

Rust decides and validates everything. The interface shows it and sends ids.

```
src/                 Svelte: screens, texts, state
  lib/app.svelte.ts  the only state, and every action
  lib/api.ts         the only door to Rust; lib/demo.ts answers in a browser
src-tauri/src/
  commands.rs        what the interface can ask for
  engine.rs          what can run; settings and sizes in memory
  backup.rs          one backup, section by section
  restore.rs         one restoration, section by section
  putting.rs         puts what was unpacked in its place, and keeps what was there
  crypto.rs          archives with a password
  files.rs           the files of one section, to choose some
  history.rs         what the app did
  library.rs         finds backups and knows what each one has
  progress.rs        states, progress and report of both
  archive.rs         one archive: pack, compress, verify
  sections.rs        what each section has
  measure.rs         sizes, and what cannot be read
  destination.rs     where backups go
  settings.rs        one JSON file
  update.rs          new versions of the app; the only network code
  place.rs           the home folder, real or fictional
  macos.rs           Brave, Claude, sleep, Trash and notifications
rescue/              the script that restores without the app
```

## One archive

1. A temporary folder gets one symlink for each item of the section, under `Sites-27DIC2026/`.
2. `/usr/bin/tar -c -H` reads it. `-H` follows only those symlinks, not the ones inside. The
   `tar` of macOS keeps extended attributes and Finder tags.
3. Rust reads the output of `tar`, compresses it and writes `Sites-27DIC2026.tar.gz.parcial` in the
   destination. There is no copy on this Mac.
4. The end of a tar has two empty blocks. Without them `tar` did not finish, and the archive fails.
5. Rust opens the file again without the cache of macOS and reads it whole. The checksum was
   computed with what `tar` sent, so a match means that the disk has the same bytes.
6. Only then the file gets its final name.

`tar` runs with a UTF-8 language: apps opened from Finder have none, and names with accents
would be rejected.

### What could not be read

When `tar` cannot open a file it leaves the rest of that folder, readable or not, and only gives the name of
the first one. So each section is looked at again right before it is packed: `measure.rs` opens every file, and
what cannot be read is excluded by its exact path and goes in the report. If `tar` still finds something that it
cannot open, that archive is discarded and the section starts again, up to three times.

A symlink of a section that points to nothing, such as a disk that is not there, is reported too. Sockets are
ignored: they only make sense while their program is open. So is a file that was deleted meanwhile.

## One backup

- The folder is the date, as in the script. If a chosen section is already there, it is
  `27DIC2026-2`. Sections that are not there join the folder of the day.
- One section fails alone. If the disk is full or left, the rest stop with the same reason.
- Progress is by weight: what `tar` will send of each section. Packing is 80 % of the work of a
  section and verifying 20 %. The time left comes from the average so far.
- `caffeinate` keeps the Mac awake, tied to the process of the app.
- Cancelling kills `tar`, deletes the partial file and keeps the verified archives.

- At the end, `Backup vlv.app.zip` goes in the folder: this app, made with `ditto` and tested with
  `unzip`. A zip keeps the permissions and symlinks that a NAS can lose. If it fails, the report
  says so and the backup is still good. In development there is no app to copy. With a password the copy is
  written again if there is one, because an older version could not open these archives.

## One restoration

1. `tar -x` unpacks in `.backup-vlv-restore-…`, next to where things go. Rust feeds it and reads the
   archive to its last byte, so the checksum is always compared.
2. Only if everything was good, each item takes its place with a change of name. Nothing moves before.
3. **Replace** renames what was there to `Sites.antes-20261227-101500`. macOS does not let anyone move
   Desktop, Documents, Pictures or Music, so there the contents move instead.
4. **Merge** adds what is missing. An older file is updated, and its previous version goes to the
   `.antes-` folder. If one side is a folder and the other is not, it stays and the report says so. If the
   place is a symlink to another disk, the `.antes-` folder is on that disk.

- Keys end with modes 700, 600 and 644, or SSH refuses them.
- Brave and Claude have to be closed if they are restored in the home folder.
- It stops before the disk is full, and refuses to replace a folder that has the backup inside.
- `claude` goes last. A backup of the script with everything in one file has to be read first to know
  what it has; its sections are unpacked together.
- What a shutdown leaves half unpacked is deleted the next time the app opens.

Backups are looked for in the destination, in Downloads (where the script leaves them) if there is Full
Disk Access, and in the folders that the user chooses. The interface only gets an id of each one.

### Only some files

`tar -t` gives the names of one section, and Rust keeps them while the screen is open. The interface
gets a position for each one and sends positions back. tar reads names as patterns, so they are escaped.
Each file takes its place like a section does, and the whole archive is still checked. The content of a hard
link can be in a file that was not chosen: then the section is unpacked whole and only what was chosen is placed.

## Own folders

An own folder is another section. Its id is `own:Work/Movies` and its archive
`Carpeta-Work›Movies-27DIC2026.tar.gz`: the name alone says where it goes, so another Mac or the script can
restore it. It has to be inside the home folder and not overlap another section. `tar` lists accents apart from
their letter, so names are compared in both spellings.

## What can be built again

If the user turns it on, `measure.rs` finds each `node_modules` next to a `package.json` and each `target` next
to a `Cargo.toml`, and tar gets their exact paths. A folder that only has the same name is saved. It only
looks in Desktop, Documents, Sites and own folders.

## Cleaning

A backup is old if every section in it has enough newer copies in the same place. Backups in one file are
never old, because nobody knows what they have. Rust decides again when the user confirms, and only of what
was shown. If the disk has no Trash, nothing is deleted.

## Password

With a password each archive is `Sites-27DIC2026.tar.gz.age`: the same archive inside the public format of
age, version 1. It was chosen because it is documented, other tools open it, and it notices a wrong password and any
changed byte. What is read back after writing goes through the password too.

The password is only in the Keychain, never in the settings, in an argument or in a message. The Keychain keeps
all those that were used, one in each line and the newest first, so changing it does not close the older backups on
this Mac. One that the user writes for a backup of another Mac is only in memory. If the setting is on and the
Keychain has nothing, the backup does not start.

`backup-vlv --decrypt FILE` reads the password from its input and writes the archive to its output, without a window.
The rescue script uses it with the copy of the app that is inside the backup. `src-tauri/tests/27DIC2026` is a
backup with password that later versions have to keep opening.

## The destination

The settings keep the folder, its mount point and, for a NAS, its address. If the NAS is off,
`/Volumes/nas/backups` could be an ordinary folder, so the mount point has to match too. Connect
opens the address, and macOS mounts it and asks for the password. The app never sees it.

A folder inside a section is refused: the backup would contain itself.

## Quitting

Closing the window or pressing ⌘Q during a backup asks first. Quit is our own menu item because
the one of macOS does not ask. Quitting from the Dock or shutting down cannot be stopped, so
the app cancels and has five seconds to delete the partial file.

## Updates

The app asks for `latest.json` in its GitHub releases on opening and every 6 hours, unless that is off, and only
after the first screen was answered. A search that fails on its own says nothing.
It downloads only after a click. The package must have the signature of the key in `tauri.conf.json` for the version that it announces, so neither a changed file nor an old version passed off as
new is installed. That signature is the author's, apart from the one of macOS.

Replacing the app takes the same turn as a backup or a restoration: with one running, Rust refuses, and from then on nothing starts until the
app opens again. If the window of the update is closed during the download, the app does not restart and the package waits.
The interface never calls the plugin, only three commands of our own. Without a public key, or outside a packaged
app, all this is off.

Every version is signed with the same certificate, so macOS keeps Full Disk Access and the Keychain keeps opening for the app.

## Permissions

macOS does not say whether an app has Full Disk Access, so the app tries to open what needs it.
The first screen explains why before anything is read. Without it the app still works, and a
section that cannot be read says so.

## Dependencies

| Crate | Why |
| --- | --- |
| `flate2` with `zlib-rs` | Compress and verify, in Rust |
| `rustix` | Free space, mount point, reading without the cache |
| `tempfile` | The folder of symlinks |
| `objc2-app-kit`, `objc2-foundation` | Whether Brave or Claude are open. Tauri already uses them |
| `objc2-user-notifications`, `block2` | Say that it ended, if the user is in another app. macOS asks for permission the first time that something runs |
| `age` | Encrypt with a password, without inventing a format. It is the largest one: about 70 packages |
| `security-framework` | Keep the password in the Keychain |
| `tauri-plugin-updater` | Check the signature of a new version and put it in place of this one |
| `tauri-plugin-dialog`, `-opener`, `-single-instance` | Choose a folder, open the backup, only one app |

There is no `unsafe` code.
