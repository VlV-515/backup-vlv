//! Whole backups over fictional homes, checked with the tools of macOS and with the rescue script.

use crate::backup::{Report, State, Tools};
use crate::engine::Engine;
use crate::place::Place;
use crate::sections::{Id, SECTIONS};
use crate::settings::Preferences;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use tempfile::TempDir;

const BRAVE: &str = "Library/Application Support/BraveSoftware/Brave-Browser";

struct Mac {
    _folder: TempDir,
    home: PathBuf,
    nas: PathBuf,
}

fn put(path: impl AsRef<Path>, text: impl AsRef<[u8]>) {
    let path = path.as_ref();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

fn closed() -> Tools {
    Tools { is_brave_open: |_| false, brew: None }
}

impl Mac {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().canonicalize().unwrap();
        let (home, nas) = (root.join("home"), root.join("nas with spaces"));
        fs::create_dir_all(&nas).unwrap();
        put(home.join(".claude/settings.json"), "{}");
        put(home.join(".claude.json"), "{}");
        put(home.join("Library/Application Support/Claude/a"), "a");
        put(home.join(".ssh/id_ed25519"), "not a real key");
        mode(&home.join(".ssh/id_ed25519"), 0o600);
        put(home.join("Desktop/nota.txt"), "hola");
        put(home.join("Pictures/2026/Playa ñandú 🌊.jpg"), vec![9; 3_000_000]);
        put(home.join("Sites/app/index.html"), "<p>hola");
        symlink("index.html", home.join("Sites/app/link")).unwrap();
        symlink("/usr/share/dict", home.join("Sites/outside")).unwrap();
        put(home.join(BRAVE).join("Default/History"), "h");
        put(home.join(BRAVE).join("Default/Cache/big"), "cache");
        put(home.join(BRAVE).join("Default/Service Worker/CacheStorage/x"), "cache");
        put(home.join(BRAVE).join("Default/Service Worker/Database/x"), "keep");
        put(home.join(".zshrc"), "export A=1");
        put(home.join(".config/tool/config"), "x");
        Self { _folder: folder, home, nas }
    }

    fn engine_with(&self, tools: Tools) -> Engine {
        let engine = Engine::new(Place::fictional(&self.home).unwrap(), tools);
        engine.choose_destination(&self.nas).unwrap();
        engine
    }

    fn engine(&self) -> Engine {
        self.engine_with(closed())
    }
}

fn all() -> Vec<Id> {
    SECTIONS.iter().map(|section| section.id).collect()
}

fn back_up(engine: &Engine, ids: &[Id]) -> Report {
    engine.back_up(ids, &mut |_| {}).unwrap()
}

fn states(report: &Report) -> Vec<State> {
    report.sections.iter().map(|one| one.state).collect()
}

fn reasons(report: &Report) -> Vec<Option<&'static str>> {
    report.sections.iter().map(|one| one.reason).collect()
}

fn names(folder: &Path) -> Vec<String> {
    let mut found: Vec<_> =
        fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    found.sort();
    found
}

#[test]
fn the_rescue_script_restores_what_the_app_saves() {
    let mac = Mac::new();
    let note = mac.home.join("Desktop/nota.txt");
    assert!(Command::new("/usr/bin/xattr").args(["-w", "dev.vlv.test", "blue"]).arg(note).status().unwrap().success());
    let engine = mac.engine();
    let mut steps = Vec::new();
    let report = engine.back_up(&all(), &mut |progress| steps.push(progress.overall)).unwrap();

    assert!(states(&report).iter().all(|state| *state == State::Verified), "{report:?}");
    assert!(steps.is_sorted() && steps.last() == Some(&1.0), "{steps:?}");
    let folder = report.path.unwrap();
    assert_eq!(names(&folder).len(), report.sections.len() + 1);
    assert!(engine.settings().unwrap().last_backup.is_some());

    // With the copy inside the backup, as on a new Mac.
    let restored = mac.nas.join("restored");
    let mut script = Command::new("/bin/bash");
    script.arg(folder.join("respaldo-mac.sh")).arg("restaurar").arg(&folder).arg("--destino").arg(&restored).arg("--si");
    let output = script.env("HOME", &mac.home).env("LC_ALL", "en_US.UTF-8").output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));
    let items = [".claude", ".claude.json", ".ssh", "Desktop", "Sites", ".zshrc", ".config"];
    for item in items.into_iter().chain(["Library/Application Support/Claude"]) {
        let same = Command::new("/usr/bin/diff").arg("-r").arg(mac.home.join(item)).arg(restored.join(item)).status().unwrap();
        assert!(same.success(), "{item}");
    }
    // tar writes the accents in their other form, so the name differs but opens the same file.
    let photo = "Pictures/2026/Playa ñandú 🌊.jpg";
    assert!(fs::read(restored.join(photo)).unwrap() == fs::read(mac.home.join(photo)).unwrap());
    let brave = restored.join(BRAVE).join("Default");
    assert_eq!(names(&brave), ["History", "Service Worker"]);
    assert_eq!(names(&brave.join("Service Worker")), ["Database"]);
    assert_eq!(fs::read_link(restored.join("Sites/outside")).unwrap(), Path::new("/usr/share/dict"));
    let tag = Command::new("/usr/bin/xattr").args(["-p", "dev.vlv.test"]).arg(restored.join("Desktop/nota.txt")).output();
    assert_eq!(tag.unwrap().stdout, b"blue\n");
}

#[test]
fn never_replaces_an_earlier_backup() {
    let mac = Mac::new();
    let engine = mac.engine();
    let first = back_up(&engine, &[Id::Ssh]).path.unwrap();
    // Another section of the same day joins it, as with the script.
    assert_eq!(back_up(&engine, &[Id::Desktop]).path.unwrap(), first);
    let second = back_up(&engine, &[Id::Ssh, Id::Sites]).path.unwrap();
    assert_eq!(second.display().to_string(), format!("{}-2", first.display()));
    assert_eq!((names(&first).len(), names(&second).len()), (3, 3));
}

#[test]
fn the_archives_are_only_for_their_owner() {
    let mac = Mac::new();
    let folder = back_up(&mac.engine(), &[Id::Ssh]).path.unwrap();
    let archive = folder.join(&names(&folder)[0]);
    assert_eq!(fs::metadata(archive).unwrap().permissions().mode() & 0o777, 0o600);
}

#[test]
fn says_what_it_could_not_read_and_saves_the_rest() {
    let mac = Mac::new();
    put(mac.home.join("Sites/app/secret"), "x");
    mode(&mac.home.join("Sites/app/secret"), 0);
    fs::create_dir(mac.home.join("Sites/closed")).unwrap();
    mode(&mac.home.join("Sites/closed"), 0);
    // A socket is not worth a warning.
    let _socket = std::os::unix::net::UnixListener::bind(mac.home.join("Sites/s")).unwrap();
    mode(&mac.home.join("Desktop"), 0);
    let engine = mac.engine();
    let measured = Mutex::new(Vec::new());
    engine.measure(&|one| measured.lock().unwrap().push(one));
    let denied: Vec<_> = measured.into_inner().unwrap().into_iter().filter(|one| one.denied).map(|one| one.id).collect();
    let report = back_up(&engine, &[Id::Ssh, Id::Desktop, Id::Sites]);
    for closed in ["Desktop", "Sites/closed"] {
        mode(&mac.home.join(closed), 0o755);
    }

    assert_eq!(denied, [Id::Desktop]);
    assert_eq!(states(&report), [State::Verified, State::Failed, State::Warned]);
    assert_eq!(report.sections[1].reason, Some("denied"));
    let sites = &report.sections[2];
    let mut notes = sites.notes.clone();
    notes.sort();
    assert_eq!((sites.note_count, notes), (2, vec!["~/Sites/app/secret".to_owned(), "~/Sites/closed".to_owned()]));
    assert!(engine.settings().unwrap().last_backup.is_none());
}

#[test]
fn skips_brave_while_it_is_open() {
    let mac = Mac::new();
    let report = back_up(&mac.engine_with(Tools { is_brave_open: |_| true, brew: None }), &[Id::Brave, Id::Ssh]);
    assert_eq!(states(&report), [State::Verified, State::Skipped]);
}

#[test]
fn cancelling_leaves_nothing_half_written() {
    let mac = Mac::new();
    let engine = mac.engine();
    let cancel = &mut |progress: &crate::backup::Progress| {
        if progress.sections[1].state == State::Packing {
            engine.stop();
        }
    };
    let report = engine.back_up(&[Id::Ssh, Id::Pictures, Id::Sites], cancel).unwrap();
    assert_eq!(states(&report), [State::Verified, State::Cancelled, State::Cancelled]);
    assert_eq!(names(&report.path.unwrap()).len(), 2);
    assert!(!engine.is_running() && engine.settings().unwrap().last_backup.is_none());

    // The folder of the day keeps what it had.
    let report = engine.back_up(&[Id::Pictures], &mut |_| engine.stop()).unwrap();
    assert_eq!(report.path, None);
    assert_eq!(names(&mac.nas).len(), 1);
}

#[test]
fn stops_when_the_destination_leaves() {
    let mac = Mac::new();
    let engine = mac.engine();
    let away = mac.nas.with_file_name("away");
    let leave = &mut |progress: &crate::backup::Progress| {
        if progress.sections[1].state == State::Verifying && !away.exists() {
            fs::rename(&mac.nas, &away).unwrap();
        }
    };
    let report = engine.back_up(&[Id::Ssh, Id::Pictures, Id::Sites], leave).unwrap();
    assert_eq!(reasons(&report), [None, Some("disconnected"), Some("disconnected")]);
    assert_eq!(engine.back_up(&[Id::Ssh], &mut |_| {}).unwrap_err().code, "disconnected");
    assert!(!mac.nas.exists());
}

#[test]
fn a_full_disk_stops_the_backup() {
    let mac = Mac::new();
    let folder = tempfile::tempdir().unwrap();
    let (image, mount) = (folder.path().join("small.dmg"), folder.path().join("mount"));
    let (image, at) = (image.to_str().unwrap(), mount.to_str().unwrap());
    let run = |args: &[&str]| Command::new("/usr/bin/hdiutil").args(args).output().unwrap().status.success();
    assert!(run(&["create", "-size", "6m", "-fs", "HFS+", "-volname", "Small", image]));
    assert!(run(&["attach", image, "-nobrowse", "-mountpoint", at]));
    // Noise, so that it does not compress.
    let mut seed = 7u32;
    let noise = std::iter::repeat_with(|| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed.to_le_bytes()
    });
    put(mac.home.join("Music/song.wav"), noise.take(4_000_000).flatten().collect::<Vec<u8>>());
    let engine = mac.engine();
    let chosen = engine.choose_destination(&mount);
    let report = engine.back_up(&[Id::Ssh, Id::Music, Id::Sites], &mut |_| {});
    let left = report.as_ref().ok().and_then(|report| report.path.as_deref()).map(names);
    assert!(run(&["detach", at, "-force"]));

    chosen.unwrap();
    assert_eq!(reasons(&report.unwrap()), [None, Some("no_space"), Some("no_space")]);
    assert_eq!(left.map(|names| names.len()), Some(2));
}

#[test]
fn saves_what_homebrew_has() {
    let mac = Mac::new();
    let brew = mac.home.join("brew");
    put(&brew, "#!/bin/sh\necho 'brew \"git\"' > \"${4#--file=}\"\n");
    mode(&brew, 0o755);
    let engine = mac.engine_with(Tools { brew: Some(brew.clone()), ..closed() });
    let report = back_up(&engine, &[Id::Home]);
    assert_eq!(states(&report), [State::Verified]);
    let folder = report.path.unwrap();
    let listing = Command::new("/usr/bin/tar").arg("-tzf").arg(folder.join(&names(&folder)[0])).output().unwrap();
    assert!(String::from_utf8(listing.stdout).unwrap().contains("/Brewfile\n"));

    put(&brew, "#!/bin/sh\nexit 1\n");
    let report = back_up(&engine, &[Id::Home]);
    assert!(report.sections[0].no_brewfile && report.sections[0].state == State::Warned);
}

#[test]
fn settings_survive_and_the_destination_is_safe() {
    let mac = Mac::new();
    let engine = mac.engine();
    let before = engine.settings().unwrap().destination;
    let preferences = Preferences { unchecked: vec![Id::Music], welcomed: true, ..Preferences::default() };
    engine.save_preferences(preferences.clone()).unwrap();
    let again = Engine::new(Place::fictional(&mac.home).unwrap(), closed());
    let settings = again.settings().unwrap();
    assert_eq!((settings.destination, settings.preferences), (before, preferences));
    assert!(!again.snapshot().unwrap().sections.contains(&Id::Gpg));

    put(mac.home.join("Library/Application Support/BackupVLv/settings.json"), "{ damaged");
    let broken = Engine::new(Place::fictional(&mac.home).unwrap(), closed());
    assert_eq!(broken.snapshot().err().unwrap().code, "settings");
    assert!(broken.reset_settings().is_ok());
}
