# Publish a version

GitHub Releases is the main source. SourceForge is a copy.

1. Put the same version in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` and the
   README, and write `.github/release-notes/vX.Y.Z.md`.
2. Run everything in [Check](commands.md#check).
3. Look for personal data, paths of a Mac, keys and references to a workplace in the code and in the history.
4. Commit, and run `./scripts/package-release.sh`. It leaves the zip and its checksum in `dist/`, and publishes nothing.
   Then run `./scripts/package-update.sh`, which asks for the password of the [key](#key-for-updates) and leaves
   `Backup-vlv-X.Y.Z-macos-arm64.app.tar.gz` and `latest.json`. The app shows the notes up to `## Updating` or `## Install`.
5. Tag `vX.Y.Z`, push `main` and the tag, and create the release with the notes, the zip, the checksum, the `.app.tar.gz` and
   `latest.json`. Installed apps read `latest.json` from the release marked as latest: without it they find no updates.
   Drafts and prereleases are not offered.
6. Download the zip from the release, compare the checksum and open the app.
7. In SourceForge, open **Files**, add the folder `vX.Y.Z` and upload the zip and the checksum, with the notes as `readme.md`. Mark the
   zip as the default download for macOS.

## Key for updates

Create it once, outside the repository, with a password:

```sh
mkdir -p ~/.tauri
npx tauri signer generate -w ~/.tauri/backup-vlv.key
```

Copy the content of `~/.tauri/backup-vlv.key.pub` to `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`. That half
is public. While it is empty, the app does not look for updates.

**Keep a copy of `backup-vlv.key` and its password outside this Mac, and never publish them.** Without them no installed
app can be updated again, and anyone who has them can sign updates. The first version with a key is installed by hand; the
next ones arrive on their own.

To use another file, set `TAURI_SIGNING_PRIVATE_KEY_PATH`.

## Signing

macOS ties Full Disk Access to the signature. Every version has to be signed with the same certificate, `Backup vlv local`,
which `package-app.sh` uses on its own; `package-update.sh` refuses an app without one. Compare this line with the one of
the installed app. It must have the same `certificate leaf`:

```sh
codesign -d -r- "dist/Backup vlv.app"
```

**Do not delete `Backup vlv local` from Keychain Access.** Its key cannot be exported, so releases always come from this
Mac. A new certificate is another signature, and everyone would have to give the permission again.
