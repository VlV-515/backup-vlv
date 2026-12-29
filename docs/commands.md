# Commands

Run them from the repository root.

## Set up

Requires the Xcode Command Line Tools, Node.js 22 or later and Rust stable.

```sh
npm install
```

If `cargo` is not found right after installing Rust, open a new terminal or run
`source "$HOME/.cargo/env"`.

## Run

| Command | What it does |
| --- | --- |
| `npm run app` | Opens the real app over a temporary, fictional home and NAS. Rebuilds on save. |
| `npm run dev` | Serves only the interface at `http://127.0.0.1:1460`, with fictional data. |
| `./scripts/demo-home.sh FOLDER [SCALE]` | Creates a fictional home. Scale 20 takes about 1.2 GB. |

To open the packaged app over a fictional home:

```sh
BACKUP_HOME=/path/to/fictional/home "dist/Backup vlv.app/Contents/MacOS/backup-vlv"
```

In a fictional home, Brave is open while `SingletonLock` exists in its folder, and Claude while
`.demo-claude` exists. Its Trash is `.Trash` inside it. It never sends notifications,
unless `BACKUP_NOTIFY=1`. Its Keychain is the file `.demo-keychain`. The real one is only tried by hand, with an entry of
its own that is deleted at the end: `cargo test --lib keychain -- --ignored`.

The browser version accepts `?lang=es`, `?theme=light`, `?first` (no destination yet), `?off` (the NAS is
not connected), `?tight` (little space), `?brave` (Brave is open), `?claude` (Claude is open), `?single` (a backup in one file), `?empty` (no backups), `?full` (the newest backup has everything), `?own` (an own folder), `?notrash` (a disk without Trash), `?password` (new backups have one),
`?locked` (the backups ask for it: `demo1234`), `?denied` (without permission),
`?access` (first screen), `?notes` (something could not be read), `?failure` (the NAS leaves in the middle),
`?broken` (damaged settings), `?update` (there is a new version), `?update=fail` (its download fails), `?nogithub` (GitHub does not answer) and `?time=2000` (duration of a backup, in milliseconds).

## Check

| Command | What it does |
| --- | --- |
| `npm run check` | Types and Svelte warnings |
| `npm test` | How a backup ends, sizes and dates, and matching English and Spanish texts |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Whole backups and restorations over fictional homes: with the app and with the script, replace and merge, another folder, some files, own folders, cleaning, damaged archives, a full disk, a disk that leaves, cancelling, files that cannot be read |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Rust lints |
| `./rescue/probar-ida-y-vuelta.sh` | The script alone: back up, restore and compare |

## Package

`./scripts/package-app.sh` leaves a signed app in `dist/Backup vlv.app`. The version comes
from `package.json`. Set `CODESIGN_IDENTITY` to sign with a Developer ID.

`./scripts/package-release.sh` also leaves the zip and its checksum for a release. See [RELEASE.md](RELEASE.md).

`./scripts/package-update.sh` signs the app in `dist/` as an update and writes `latest.json`. It needs the
[key for updates](RELEASE.md#key-for-updates).

Without a certificate, macOS sees each build as another app and forgets its permissions. Run
`./scripts/local-certificate.sh` once to create one in the login keychain, only for this Mac;
`package-app.sh` uses it from then on. To remove it, delete `Backup vlv local` in Keychain Access.

## Icon

Edit `src-tauri/icons/icon.svg`, then run `./scripts/generate-icons.sh`.
