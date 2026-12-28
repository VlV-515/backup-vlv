# Publish a version

GitHub Releases is the main source. SourceForge is a copy.

1. Put the same version in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` and the
   README, and write `.github/release-notes/vX.Y.Z.md`.
2. Run everything in [Check](commands.md#check).
3. Look for personal data, paths of a Mac, keys and references to a workplace in the code and in the history.
4. Commit, and run `./scripts/package-release.sh`. It leaves the zip and its checksum in `dist/`, and publishes nothing.
5. Tag `vX.Y.Z`, push `main` and the tag, and create the release with the notes, the zip and the checksum.
6. Download the zip from the release, compare the checksum and open the app.
7. In SourceForge, open **Files**, add the folder `vX.Y.Z` and upload the same files, with the notes as `readme.md`. Mark the
   zip as the default download for macOS.
