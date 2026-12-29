---
name: backup-vlv-development
description: Build, fix, test and package Backup vlv, the macOS backup app made with Tauri 2, Rust and Svelte 5. Use for any change to its sections, archives, verification, destination, permissions, screens, settings, texts, packaging or docs.
---

# Backup vlv development

## Where to change what

| Change | Start in |
| --- | --- |
| What a section has, and what is left out | `src-tauri/src/sections.rs` |
| Sizes and what cannot be read | `src-tauri/src/measure.rs` |
| Packing, compressing and verifying one archive | `src-tauri/src/archive.rs` |
| Order, progress, cancel and the report | `src-tauri/src/backup.rs` |
| Restoring, and putting things in their place | `src-tauri/src/restore.rs`, `putting.rs` |
| Password | `src-tauri/src/crypto.rs`, `src/components/PasswordDialog.svelte` |
| Choosing files of a backup | `src-tauri/src/files.rs`, `src/components/Files.svelte` |
| Finding backups, and which are old | `src-tauri/src/library.rs` |
| What can run, and settings in memory | `src-tauri/src/engine.rs` |
| NAS, external disks and free space | `src-tauri/src/destination.rs` |
| Brave, Claude and keeping the Mac awake | `src-tauri/src/macos.rs` |
| New versions of the app | `src-tauri/src/update.rs`, `src/components/UpdateDialog.svelte`, `scripts/package-update.sh` |
| The menu and quitting | `menu.rs`, `lib.rs` |
| An action or shared state | `src/lib/app.svelte.ts` |
| How a backup ended | `src/lib/report.ts` |
| Texts | `src/lib/i18n.svelte.ts` |
| Restoring without the app | `rescue/respaldo-mac.sh` |

## Add a section

1. Add it to `Id` and `SECTIONS`, and to `Section` in `lib/types.ts`.
2. Add it to the script (`items_de`, `normaliza`, help), or the script cannot restore it.
3. Give it an icon in `SectionIcon.svelte`, its two texts, and an example in `lib/demo.ts` and
   `scripts/demo-home.sh`.
4. Add a file of it to `the_rescue_script_restores_what_the_app_saves` and
   `restores_everything_on_a_new_mac` in `tests.rs`.

## Verify

1. `npm run check && npm test`, `cargo test` and `cargo clippy`.
2. `npm run dev` shows the interface with fictional data in a browser.
3. The browser does not prove that the real app works. `npm run app` opens it over a fictional
   home with a fictional NAS. It takes over the user's screen: say so first.
4. If startup, permissions or packaging changed, run `./scripts/package-app.sh`. Test permissions
   from `/Applications`, never from `dist/`.

## Finish

Update the docs that the change makes wrong, and commit locally.
