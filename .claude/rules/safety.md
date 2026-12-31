# Safety of the backups

A backup that looks good and is not is the worst bug this app can have.

- Nothing counts as saved before `archive::verify` read it back from the disk, with its
  checksum and its full length. Never show "verified" for anything else.
- Nothing is ever replaced. A backup goes in the folder of the day, or in `27DIC2026-2` if one of
  its sections is already there. Archives are created with `create_new` as `*.parcial` and renamed. Only the copy of the
  app is written again, in a backup with a password, once the new one was tested.
- A partial file is deleted however the backup ends: error, cancel or quit. Finished archives stay.
- A backup never writes in what it saves. The app deletes nothing except its own partial files and
  `.backup-vlv-restore-…` folders.
- A restoration moves nothing of the user until the archive was unpacked and its checksum matched. What
  was there stays next to it as `.antes-…`, and the report says where.
- `tar` abandons the rest of a folder when it cannot open a file. What cannot be read is excluded before, and an
  archive where `tar` says "Can't open" is never kept.
- What could not be read is always reported, with its path. A backup with something missing never
  says "complete" without notes, and does not count as the last backup if a section failed.
- The destination has to exist and be on the same disk as when it was chosen: a NAS that is
  off must not fill this Mac. It cannot be inside a section.
- Old backups only go to the Trash, after the user confirms, and never the last copy of a section. A disk
  without Trash deletes nothing.
- What the user leaves out is found by what it is, not only by its name, and the report counts it.
- The interface sends ids of sections and of backups. No command receives a path.
- Keep the names in `sections.rs` and the format of the archives: `rescue/respaldo-mac.sh` restores
  them, and a test proves it. A copy of the app goes inside every backup.
- With a password, a backup never starts without it, and nothing is saved in clear next to it. The password is only in
  the Keychain: never in settings, arguments, messages or errors. Those used before are kept there.
- Without a password, archives have keys and sessions without encryption. They are created with mode 600. Never print
  what is inside `ssh`, `gpg`, `tauri`, `claude`, `home` or `brave`.
- Brave is skipped while it is open. Its databases would be copied half written. Claude is also skipped
  if it is open when it is restored.
- If the settings cannot be read, stop and say so.
- Tests and fictional homes never use the real Trash or the real Keychain.
- No telemetry. The only network code is `update.rs`, which asks the GitHub releases of the app for a new version
  and downloads the one that the user accepts. It can be turned off, sends nothing about the user, their files or
  their backups, and never downloads or installs without a click. Add no other.
- Apart from that, the app only opens the address of the NAS when the user presses Connect. Homebrew runs with its
  updates and analytics turned off.
- An update is installed only with a valid signature for the version that it announces, and never while something runs
  (`Engine::replace_app`). Never weaken that, and never put the private key in the repository or in a log.
- Never test over real folders or a real NAS. Tests use temporary homes; the app uses
  `BACKUP_HOME`, and development builds do not start without it.
