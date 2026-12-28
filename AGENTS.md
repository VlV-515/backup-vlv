# Backup vlv agent guide

Backup vlv is a personal, open source, macOS-only backup app. The user opens it, checks
what to save and presses one button. Each section becomes one compressed archive, written
straight into a NAS, an external disk or a folder, and read back before it counts as done.

## Start here

- Before editing, read `.claude/rules/`. `safety.md` comes before everything else.
- For implementation work, use `.claude/skills/backup-vlv-development/SKILL.md`.
- `docs/ARCHITECTURE.md` explains the modules and why they are that way.
- `rescue/` has the script that restores a backup without the app, with its own notes.

## Stack

Tauri 2 and Rust to measure, pack and verify. The `tar` of macOS reads the files. Svelte 5,
TypeScript and Vite for the interface.

## Commands

```sh
npm run check && npm test
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
./rescue/probar-ida-y-vuelta.sh
./scripts/package-app.sh
```

`docs/commands.md` has the full list. If `cargo` is not found, run
`source "$HOME/.cargo/env"`.

## Scope

- macOS 13 or later only.
- Manual only, by decision of the user: no schedule, no login item and no menu bar icon.
  Closing the window quits the app. Time Machine already covers periodic backups.
- No cloud and no incremental backups.
- A section of the app appears in the sidebar only when it works.
- Do not add company or workplace references. Examples, screenshots and tests use
  fictional files.

## Roadmap

- 0.2.0: restore, also what the script saved: replace or merge, try first, see the backups.
- 0.3.0: own folders, exclusions, history, restore one file, clean old backups.
- 0.4.0: encryption with a password.

## Git

Commit each finished piece of work locally, with `feat:`, `fix:`, `docs:` or `chore:`.
Do not push, tag or publish unless the user asks.
