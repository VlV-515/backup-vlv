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
  files.rs           the files of one section, to choose some
  history.rs         what the app did
  library.rs         finds backups and knows what each one has
  progress.rs        states, progress and report of both
  archive.rs         one archive: pack, compress, verify
  sections.rs        what each section has
  measure.rs         sizes, and what cannot be read
  destination.rs     where backups go
  settings.rs        one JSON file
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

`tar` gives only the name of a file that it cannot open, and says nothing of a closed folder. So
`measure.rs` keeps the full paths while it measures, and `backup.rs` joins both lists. Sockets
are ignored: they only make sense while their program is open.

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
  says so and the backup is still good. In development there is no app to copy.

## One restoration

1. `tar -x` unpacks in `.backup-vlv-restore-…`, next to where things go. Rust feeds it and reads the
   archive to its last byte, so the checksum is always compared.
2. Only if everything was good, each item takes its place with a change of name. Nothing moves before.
3. **Replace** renames what was there to `Sites.antes-20261227-101500`. macOS does not let anyone move
   Desktop, Documents, Pictures or Music, so there the contents move instead.
4. **Merge** adds what is missing. An older file is updated, and its previous version goes to the
   `.antes-` folder. If one side is a folder and the other is not, it stays and the report says so.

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
Each file takes its place like a section does, and the whole archive is still checked.

## Own folders

An own folder is another section. Its id is `own:Work/Movies` and its archive
`Carpeta-Work›Movies-27DIC2026.tar.gz`: the name alone says where it goes, so another Mac or the script can
restore it. It has to be inside the home folder and not overlap another section.

## What can be built again

If the user turns it on, `measure.rs` finds each `node_modules` next to a `package.json` and each `target` next
to a `Cargo.toml`, and tar gets their exact paths. A folder that only has the same name is saved. It only
looks in Desktop, Documents, Sites and own folders.

## Cleaning

A backup is old if every section in it has enough newer copies in the same place. Backups in one file are
never old, because nobody knows what they have. Rust decides again when the user confirms, and only of what
was shown. If the disk has no Trash, nothing is deleted.

## The destination

The settings keep the folder, its mount point and, for a NAS, its address. If the NAS is off,
`/Volumes/nas/backups` could be an ordinary folder, so the mount point has to match too. Connect
opens the address, and macOS mounts it and asks for the password. The app never sees it.

A folder inside a section is refused: the backup would contain itself.

## Quitting

Closing the window or pressing ⌘Q during a backup asks first. Quit is our own menu item because
the one of macOS does not ask. Quitting from the Dock or shutting down cannot be stopped, so
the app cancels and has five seconds to delete the partial file.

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
| `tauri-plugin-dialog`, `-opener`, `-single-instance` | Choose a folder, open the backup, only one app |

There is no `unsafe` code.
