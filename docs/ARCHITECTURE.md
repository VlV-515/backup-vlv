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
  archive.rs         one archive: pack, compress, verify
  sections.rs        what each section has
  measure.rs         sizes, and what cannot be read
  destination.rs     where backups go
  settings.rs        one JSON file
  place.rs           the home folder, real or fictional
  macos.rs           Brave and sleep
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
| `objc2-app-kit`, `objc2-foundation` | Whether Brave is open. Tauri already uses them |
| `tauri-plugin-dialog`, `-opener`, `-single-instance` | Choose a folder, open the backup, only one app |

There is no `unsafe` code.
