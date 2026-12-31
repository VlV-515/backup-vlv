//! Whole backups over fictional homes, checked with the tools of macOS and with the rescue script.

use crate::backup::{APP_NAME, Open, Tools};
use crate::engine::Engine;
use crate::place::Place;
use crate::progress::{Progress, Report, State};
use crate::restore::Mode;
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
    Tools { open: |_| Open::default(), brew: None, secrets: crate::FICTIONAL_SECRETS, trash: crate::fictional_trash, app: None }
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
        put(home.join(".tauri/demo.key"), "not a real key");
        mode(&home.join(".tauri/demo.key"), 0o600);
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
    assert_eq!(names(&folder).len(), report.sections.len());
    assert!(engine.settings().unwrap().last_backup.is_some());

    let restored = mac.nas.join("restored");
    let mut script = Command::new("/bin/bash");
    script
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../rescue/respaldo-mac.sh"))
        .arg("restaurar")
        .arg(&folder)
        .arg("--destino")
        .arg(&restored)
        .arg("--si");
    let output = script.env("HOME", &mac.home).env("LC_ALL", "en_US.UTF-8").output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));
    let items = [".claude", ".claude.json", ".ssh", ".tauri", "Desktop", "Sites", ".zshrc", ".config"];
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
    assert_eq!((names(&first).len(), names(&second).len()), (2, 2));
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
    // They come after and before it, in the same folder and in others.
    for name in ["app/a", "app/z", "app/deep/z", "a/a", "z/z", "blog/secret.txt"] {
        put(mac.home.join("Sites").join(name), "x");
    }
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

    let archive = fs::read_dir(report.path.unwrap()).unwrap().map(|one| one.unwrap().path());
    let archive = archive.into_iter().find(|path| path.to_string_lossy().contains("Sites-")).unwrap();
    let list = Command::new("/usr/bin/tar").arg("-tf").arg(archive).output().unwrap();
    let list = String::from_utf8(list.stdout).unwrap();
    for name in ["app/a", "app/z", "app/deep/z", "a/a", "z/z", "blog/secret.txt", "app/index.html"] {
        assert!(list.lines().any(|line| line.ends_with(&format!("/Sites/{name}"))), "{name} is missing");
    }
}

#[test]
fn sees_what_changed_after_measuring() {
    let mac = Mac::new();
    let engine = mac.engine();
    engine.measure(&|_| {});
    fs::create_dir_all(mac.home.join("Sites/later")).unwrap();
    put(mac.home.join("Sites/new\nline"), "x");
    mode(&mac.home.join("Sites/new\nline"), 0);
    mode(&mac.home.join("Sites/later"), 0);
    fs::remove_dir_all(mac.home.join(".config")).unwrap();
    symlink("/Volumes/not here/config", mac.home.join(".config")).unwrap();
    let report = back_up(&engine, &[Id::Sites, Id::Home]);
    mode(&mac.home.join("Sites/later"), 0o755);
    assert_eq!(states(&report), [State::Warned, State::Warned]);
    assert_eq!(report.sections[0].note_count, 2, "{report:?}");
    assert_eq!(report.sections[1].notes, ["~/.config"]);
}

#[test]
fn skips_brave_while_it_is_open() {
    let mac = Mac::new();
    let report =
        back_up(&mac.engine_with(Tools { open: |_| Open { brave: true, ..Open::default() }, ..closed() }), &[Id::Brave, Id::Ssh]);
    assert_eq!(states(&report), [State::Verified, State::Skipped]);
}

#[test]
fn cancelling_leaves_nothing_half_written() {
    let mac = Mac::new();
    let engine = mac.engine();
    let cancel = &mut |progress: &Progress| {
        if progress.sections[1].state == State::Packing {
            engine.stop();
        }
    };
    let report = engine.back_up(&[Id::Ssh, Id::Pictures, Id::Sites], cancel).unwrap();
    assert_eq!(states(&report), [State::Verified, State::Cancelled, State::Cancelled]);
    assert_eq!(names(&report.path.unwrap()).len(), 1);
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
    let leave = &mut |progress: &Progress| {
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
    assert_eq!(left.map(|names| names.len()), Some(1));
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

fn same(one: &Path, other: &Path) -> bool {
    Command::new("/usr/bin/diff").arg("-r").arg(one).arg(other).status().unwrap().success()
}

/// The newest backup.
fn newest(engine: &Engine) -> String {
    engine.backups().unwrap()[0].id.clone()
}

fn restore(engine: &Engine, ids: &[Id], mode: Mode, elsewhere: bool) -> Report {
    engine.restore(&newest(engine), ids, None, mode, elsewhere, &mut |_| {}).unwrap()
}

fn no_stages(folder: &Path) -> bool {
    names(folder).iter().all(|name| !name.starts_with(".backup-vlv-"))
}

#[test]
fn restores_everything_on_a_new_mac() {
    let mac = Mac::new();
    let note = mac.home.join("Desktop/nota.txt");
    assert!(Command::new("/usr/bin/xattr").args(["-w", "dev.vlv.test", "blue"]).arg(note).status().unwrap().success());
    back_up(&mac.engine(), &all());

    let new = mac.nas.with_file_name("new home");
    fs::create_dir(&new).unwrap();
    let engine = Engine::new(Place::fictional(&new).unwrap(), closed());
    assert!(engine.backups().unwrap().is_empty());
    assert_eq!(engine.look_in(&new).unwrap_err().code, "no_backups");
    assert_eq!(engine.look_in(&mac.nas).unwrap().len(), 1);
    let mut steps = Vec::new();
    let report =
        engine.restore(&newest(&engine), &all(), None, Mode::Replace, false, &mut |one| steps.push(one.overall)).unwrap();
    assert!(states(&report).iter().all(|state| *state == State::Restored), "{report:?}");
    assert!(steps.is_sorted() && steps.last() == Some(&1.0), "{steps:?}");
    assert!(report.sections.iter().all(|one| one.kept.is_empty()));
    for item in [".claude", ".claude.json", ".ssh", ".tauri", "Desktop", "Sites", ".zshrc", ".config", "Library/Application Support/Claude"]
    {
        assert!(same(&mac.home.join(item), &new.join(item)), "{item}");
    }
    let photo = "Pictures/2026/Playa ñandú 🌊.jpg";
    assert!(fs::read(new.join(photo)).unwrap() == fs::read(mac.home.join(photo)).unwrap());
    assert_eq!(names(&new.join(BRAVE).join("Default")), ["History", "Service Worker"]);
    assert_eq!(fs::read_link(new.join("Sites/outside")).unwrap(), Path::new("/usr/share/dict"));
    let tag = Command::new("/usr/bin/xattr").args(["-p", "dev.vlv.test"]).arg(new.join("Desktop/nota.txt")).output();
    assert_eq!(tag.unwrap().stdout, b"blue\n");
    assert!(no_stages(&new));
}

#[test]
fn replacing_keeps_what_was_there_and_fixes_the_keys() {
    let mac = Mac::new();
    mode(&mac.home.join(".ssh/id_ed25519"), 0o644);
    let engine = mac.engine();
    back_up(&engine, &[Id::Ssh, Id::Sites, Id::Desktop]);
    put(mac.home.join("Sites/app/index.html"), "newer");
    put(mac.home.join("Desktop/nota.txt"), "newer");
    let there = engine.existing(&newest(&engine), &[Id::Ssh, Id::Sites, Id::Gpg], None, false).unwrap();
    assert_eq!(there.iter().map(|one| one.paths.clone()).collect::<Vec<_>>(), [["~/.ssh"], ["~/Sites"]]);

    let report = restore(&engine, &[Id::Ssh, Id::Sites], Mode::Replace, false);
    assert_eq!(states(&report), [State::Restored, State::Restored]);
    assert_eq!(fs::read(mac.home.join("Sites/app/index.html")).unwrap(), b"<p>hola");
    let kept = report.sections[1].kept[0].replace('~', mac.home.to_str().unwrap());
    assert_eq!(fs::read(Path::new(&kept).join("app/index.html")).unwrap(), b"newer");
    // Not chosen, not touched.
    assert_eq!(fs::read(mac.home.join("Desktop/nota.txt")).unwrap(), b"newer");
    assert_eq!(fs::metadata(mac.home.join(".ssh/id_ed25519")).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(no_stages(&mac.home));
}

#[test]
fn merging_keeps_what_is_newer() {
    let mac = Mac::new();
    let engine = mac.engine();
    back_up(&engine, &[Id::Sites]);
    put(mac.home.join("Sites/app/index.html"), "newer");
    put(mac.home.join("Sites/mine"), "mine");
    fs::remove_file(mac.home.join("Sites/app/link")).unwrap();
    let report = restore(&engine, &[Id::Sites], Mode::Merge, false);
    assert_eq!(states(&report), [State::Restored]);
    assert_eq!(fs::read(mac.home.join("Sites/app/index.html")).unwrap(), b"newer");
    assert!(mac.home.join("Sites/mine").exists() && mac.home.join("Sites/app/link").is_symlink());
}

#[test]
fn checking_and_another_folder_do_not_touch_the_home() {
    let mac = Mac::new();
    let engine = mac.engine();
    back_up(&engine, &[Id::Ssh, Id::Sites]);
    put(mac.home.join("Sites/app/index.html"), "newer");
    let before = names(&mac.home);
    let report = restore(&engine, &[Id::Ssh, Id::Sites], Mode::Check, false);
    assert_eq!(states(&report), [State::Good, State::Good]);
    assert_eq!(report.sections[0].files, 1);

    let id = newest(&engine);
    assert_eq!(engine.restore(&id, &[Id::Ssh], None, Mode::Replace, true, &mut |_| {}).unwrap_err().code, "no_target");
    let other = mac.nas.with_file_name("other");
    fs::create_dir(&other).unwrap();
    engine.choose_target(&other).unwrap();
    assert_eq!(states(&restore(&engine, &[Id::Sites], Mode::Replace, true)), [State::Restored]);
    assert_eq!(fs::read(other.join("Sites/app/index.html")).unwrap(), b"<p>hola");
    assert_eq!((names(&mac.home), names(&other)), (before, vec!["Sites".to_owned()]));
    assert_eq!(fs::read(mac.home.join("Sites/app/index.html")).unwrap(), b"newer");
}

#[test]
fn a_damaged_backup_changes_nothing() {
    let mac = Mac::new();
    let engine = mac.engine();
    let folder = back_up(&engine, &[Id::Pictures, Id::Desktop]).path.unwrap();
    let archive = folder.join(names(&folder).into_iter().find(|name| name.starts_with("Pictures")).unwrap());
    let good = fs::read(&archive).unwrap();
    let mut flipped = good.clone();
    // The checksum, at the very end: everything was unpacked by then.
    flipped[good.len() - 6] ^= 1;
    for bad in [&flipped[..], &good[..good.len() / 2], &good[..good.len() - 9]] {
        fs::write(&archive, bad).unwrap();
        for mode in [Mode::Check, Mode::Merge, Mode::Replace] {
            let report = restore(&engine, &[Id::Pictures, Id::Desktop], mode, false);
            // The other one is fine.
            assert_eq!(reasons(&report), [None, Some("damaged")], "{mode:?}");
        }
    }
    assert!(names(&mac.home).iter().all(|name| !name.starts_with("Pictures.")) && no_stages(&mac.home));
}

#[test]
fn cancelling_a_restoration_leaves_everything_in_its_place() {
    let mac = Mac::new();
    let engine = mac.engine();
    back_up(&engine, &[Id::Ssh, Id::Pictures, Id::Sites]);
    let cancel = &mut |progress: &Progress| {
        if progress.sections[1].state == State::Unpacking {
            engine.stop();
        }
    };
    let report =
        engine.restore(&newest(&engine), &[Id::Ssh, Id::Pictures, Id::Sites], None, Mode::Replace, false, cancel).unwrap();
    assert_eq!(states(&report), [State::Restored, State::Cancelled, State::Cancelled]);
    assert!(names(&mac.home).iter().all(|name| !name.starts_with("Pictures.") && !name.starts_with("Sites.")));
    assert!(no_stages(&mac.home) && !engine.is_running());
}

#[test]
fn open_programs_and_the_backup_itself_are_not_replaced() {
    let mac = Mac::new();
    let engine = mac.engine_with(Tools { open: |_| Open { brave: false, claude: false, claude_code: true }, ..closed() });
    back_up(&engine, &[Id::Claude, Id::Ssh]);
    let report = restore(&engine, &[Id::Claude, Id::Ssh], Mode::Replace, false);
    assert_eq!(reasons(&report), [None, Some("claude_open")]);
    // To look at it, nothing has to be closed.
    assert!(restore(&engine, &[Id::Claude], Mode::Check, false).is_whole());

    let backup = names(&mac.nas)[0].clone();
    back_up(&engine, &[Id::Documents, Id::Desktop]);
    fs::rename(&mac.nas, mac.home.join("Desktop/old")).unwrap();
    engine.look_in(&mac.home.join("Desktop/old").join(backup)).unwrap();
    assert_eq!(reasons(&restore(&engine, &[Id::Desktop], Mode::Replace, false)), [Some("holds_backup")]);
    assert!(mac.home.join("Desktop/old").exists());
}

#[test]
fn restores_what_the_script_saved_in_one_file() {
    let mac = Mac::new();
    let mut script = Command::new("/bin/bash");
    script
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../rescue/respaldo-mac.sh"))
        .args(["respaldar", "--full"])
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin");
    fs::create_dir(mac.home.join("Downloads")).unwrap();
    let output = script.env("HOME", &mac.home).env("LC_ALL", "en_US.UTF-8").output().unwrap();
    let made = names(&mac.home.join("Downloads"));
    assert!(made.iter().any(|name| name.ends_with(".tar.gz")), "{made:?} {}", String::from_utf8_lossy(&output.stdout));

    let new = mac.nas.with_file_name("new home");
    fs::create_dir_all(new.join("Downloads")).unwrap();
    let archive = made.iter().find(|name| name.ends_with(".tar.gz")).unwrap();
    fs::copy(mac.home.join("Downloads").join(archive), new.join("Downloads").join(archive)).unwrap();
    // The same, unpacked.
    let loose = mac.nas.with_file_name("loose");
    fs::create_dir(&loose).unwrap();
    let unpack = Command::new("/usr/bin/tar").arg("-xzf").arg(new.join("Downloads").join(archive)).arg("-C").arg(&loose).status();
    assert!(unpack.unwrap().success());

    let engine = Engine::new(Place::fictional(&new).unwrap(), closed());
    let found = engine.backups().unwrap();
    assert_eq!((found.len(), found[0].sections.is_none()), (1, true));
    assert_eq!(engine.restore(&found[0].id, &[Id::Ssh], None, Mode::Replace, false, &mut |_| {}).unwrap_err().code, "unread");
    let read = engine.read_backup(&found[0].id, &mut |_| {}).unwrap().sections.unwrap();
    assert!([Id::Claude, Id::Ssh, Id::Sites, Id::Home].iter().all(|id| read.iter().any(|part| part.id == *id)), "{read:?}");
    let check = |report: Report, items: &[&str]| {
        assert!(states(&report).iter().all(|state| *state == State::Restored), "{report:?}");
        for item in items {
            assert!(same(&mac.home.join(item), &new.join(item)), "{item}");
        }
    };
    let ids = [Id::Ssh, Id::Claude, Id::Home];
    check(restore(&engine, &ids, Mode::Replace, false), &[".ssh", ".claude", ".claude.json", ".zshrc", ".config"]);
    // Only what was chosen.
    assert!(!new.join("Sites").exists() && !new.join("Pictures").exists());

    let loose_id = engine.look_in(&loose).unwrap().into_iter().find(|one| one.bytes == 0).unwrap();
    assert!(loose_id.sections.is_some());
    check(
        engine.restore(&loose_id.id, &[Id::Sites, Id::Claude], None, Mode::Replace, false, &mut |_| {}).unwrap(),
        &["Sites", ".claude"],
    );
    assert!(no_stages(&new));
}

#[test]
fn a_full_disk_stops_the_restoration() {
    let mac = Mac::new();
    // It takes little compressed, and a lot unpacked.
    put(mac.home.join("Music/song.wav"), vec![0; 60_000_000]);
    let engine = mac.engine();
    back_up(&engine, &[Id::Music, Id::Ssh]);
    let folder = tempfile::tempdir().unwrap();
    let (image, mount) = (folder.path().join("small.dmg"), folder.path().join("mount"));
    let (image, at) = (image.to_str().unwrap(), mount.to_str().unwrap());
    let run = |args: &[&str]| Command::new("/usr/bin/hdiutil").args(args).output().unwrap().status.success();
    assert!(run(&["create", "-size", "20m", "-fs", "HFS+", "-volname", "Small", image]));
    assert!(run(&["attach", image, "-nobrowse", "-mountpoint", at]));
    let chosen = engine.choose_target(&mount);
    let report = engine.restore(&newest(&engine), &[Id::Music, Id::Ssh], None, Mode::Replace, true, &mut |_| {});
    let left = names(&mount);
    assert!(run(&["detach", at, "-force"]));
    chosen.unwrap();
    assert_eq!(reasons(&report.unwrap()), [None, Some("no_space")]);
    assert!(
        left.contains(&".ssh".into()) && !left.iter().any(|name| name == "Music" || name.starts_with(".backup-vlv-")),
        "{left:?}"
    );
}

#[test]
fn a_copy_of_the_app_goes_in_the_backup() {
    let mac = Mac::new();
    let app = mac.nas.with_file_name("Backup vlv.app");
    put(app.join("Contents/MacOS/backup-vlv"), "#!/bin/sh");
    mode(&app.join("Contents/MacOS/backup-vlv"), 0o755);
    let engine = mac.engine_with(Tools { app: Some(app.clone()), ..closed() });
    let report = back_up(&engine, &[Id::Ssh]);
    let folder = report.path.unwrap();
    assert!(!report.no_app && names(&folder).contains(&APP_NAME.into()));
    let out = mac.nas.with_file_name("out");
    assert!(Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(folder.join(APP_NAME)).arg(&out).status().unwrap().success());
    let program = out.join("Backup vlv.app/Contents/MacOS/backup-vlv");
    assert_eq!(fs::metadata(program).unwrap().permissions().mode() & 0o777, 0o755);

    // It is said if it could not be saved, and the backup is still good.
    let engine = mac.engine_with(Tools { app: Some(mac.home.join("gone.app")), ..closed() });
    let report = back_up(&engine, &[Id::Ssh]);
    assert!(report.no_app && report.is_whole());
    assert_eq!(names(&report.path.unwrap()).len(), 1);
}

#[test]
fn own_folders_go_and_come_back() {
    let mac = Mac::new();
    put(mac.home.join("Work/Películas-old/a b.txt"), "own");
    put(mac.home.join("Work/Películas/c.txt"), "other");
    let engine = mac.engine();
    for (folder, code) in [
        ("Documents/x", "already_saved"),
        ("Library", "already_saved"),
        ("", "outside_home"),
        ("../nas with spaces", "outside_home"),
    ] {
        fs::create_dir_all(mac.home.join(folder)).unwrap();
        assert_eq!(engine.add_folder(&mac.home.join(folder)).err().unwrap().code, code, "{folder}");
    }
    engine.add_folder(&mac.home.join("Work/Películas-old")).unwrap();
    let snapshot = engine.add_folder(&mac.home.join("Work/Películas")).unwrap();
    assert_eq!(engine.add_folder(&mac.home.join("Work")).err().unwrap().code, "already_saved");
    let own: Vec<_> = snapshot.sections.into_iter().filter(|id| matches!(id, Id::Own(_))).collect();
    assert_eq!(own.len(), 2);
    assert_eq!(engine.choose_destination(&mac.home.join("Work/Películas")).unwrap_err().code, "inside_source");
    let mut ids = own.clone();
    ids.push(Id::Ssh);
    let folder = back_up(&engine, &ids).path.unwrap();
    assert_eq!(names(&folder).len(), 3, "{:?}", names(&folder));

    // On a new Mac nobody added those folders.
    let new = mac.nas.with_file_name("new home");
    fs::create_dir(&new).unwrap();
    let fresh = Engine::new(Place::fictional(&new).unwrap(), closed());
    let parts = fresh.look_in(&mac.nas).unwrap()[0].sections.clone().unwrap();
    let ids: Vec<_> = parts.iter().map(|part| part.id).collect();
    assert_eq!(ids.len(), 3);
    assert!(restore(&fresh, &ids, Mode::Replace, false).is_whole());
    assert!(same(&mac.home.join("Work"), &new.join("Work")));

    // tar writes the accents in another way.
    let id = fresh.backups().unwrap()[0].id.clone();
    let accents = *ids.iter().find(|id| **id == Id::own("Work/Películas").unwrap()).unwrap();
    let report = fresh.restore(&id, &[accents], None, Mode::Check, false, &mut |_| {}).unwrap();
    assert_eq!((states(&report), report.sections[0].files), (vec![State::Good], 1));
    let page = fresh.open_files(&id, accents, &mut |_| {}).unwrap();
    assert_eq!(page.entries.iter().map(|one| one.name.as_str()).collect::<Vec<_>>(), ["c.txt"]);
    fs::remove_file(new.join("Work/Películas/c.txt")).unwrap();
    let picks = [page.entries[0].index];
    assert!(fresh.restore(&id, &[], Some(&picks), Mode::Replace, false, &mut |_| {}).unwrap().is_whole());
    assert_eq!(fs::read_to_string(new.join("Work/Películas/c.txt")).unwrap(), "other");

    // The script knows them too.
    let with_script = mac.nas.with_file_name("script");
    let mut script = Command::new("/bin/bash");
    script.arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../rescue/respaldo-mac.sh")).arg("restaurar").arg(&folder);
    script.arg("--destino").arg(&with_script).arg("--si").env("HOME", &new).env("LC_ALL", "en_US.UTF-8");
    let output = script.output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(same(&mac.home.join("Work"), &with_script.join("Work")));

    engine.remove_folder(own[0]).unwrap();
    assert!(!engine.snapshot().unwrap().sections.contains(&own[0]) && mac.home.join("Work/Películas-old/a b.txt").exists());
}

#[test]
fn leaves_out_only_what_can_be_built_again() {
    let mac = Mac::new();
    let app = mac.home.join("Sites/ñapp [1]*");
    for file in [
        "package.json",
        "node_modules/x/node_modules/y",
        "Cargo.toml",
        "target/debug/x",
        "src/target/mine",
        "src/node_modules/mine",
    ] {
        put(app.join(file), "x");
    }
    put(mac.home.join("Documents/target/plan.txt"), "x");
    let engine = mac.engine();
    let ids = [Id::Sites, Id::Documents];
    let report = back_up(&engine, &ids);
    assert_eq!(report.sections.iter().map(|one| one.left_out).sum::<usize>(), 0);
    let preferences = Preferences { skip_rebuildable: true, ..engine.settings().unwrap().preferences };
    engine.save_preferences(preferences).unwrap();
    let report = back_up(&engine, &ids);
    assert_eq!(states(&report), [State::Verified, State::Verified]);
    assert_eq!(report.sections.iter().find(|one| one.id == Id::Sites).unwrap().left_out, 2);

    let other = mac.nas.with_file_name("other");
    fs::create_dir(&other).unwrap();
    engine.choose_target(&other).unwrap();
    restore(&engine, &ids, Mode::Replace, true);
    let back = other.join("Sites/ñapp [1]*");
    assert_eq!(names(&back), ["Cargo.toml", "package.json", "src"]);
    assert_eq!(names(&back.join("src")), ["node_modules", "target"]);
    assert!(other.join("Documents/target/plan.txt").exists());
}

#[test]
fn restores_only_some_files() {
    let mac = Mac::new();
    let odd = "Sites/app/ñandú [1]* 🌊\\x.txt";
    put(mac.home.join(odd), "odd");
    put(mac.home.join("Sites/app/deep/one.txt"), "one");
    put(mac.home.join("Sites/keep.txt"), "old");
    let engine = mac.engine();
    back_up(&engine, &[Id::Sites, Id::Ssh, Id::Home, Id::Claude]);
    let id = newest(&engine);
    put(mac.home.join("Sites/keep.txt"), "newer");
    put(mac.home.join("Sites/app/deep/one.txt"), "newer");
    fs::remove_file(mac.home.join(odd)).unwrap();

    assert_eq!(engine.browse(None, "").unwrap_err().code, "unread");
    let page = engine.open_files(&id, Id::Sites, &mut |_| {}).unwrap();
    let find = |page: &crate::files::Page, name: &str| {
        page.entries.iter().find(|one| one.name == name).unwrap_or_else(|| panic!("{name} {page:?}")).index
    };
    let app = engine.browse(Some(find(&page, "app")), "").unwrap();
    let picks = [find(&app, "n\u{303}andu\u{301} [1]* 🌊\\x.txt"), find(&app, "deep")];
    let there = engine.existing(&id, &[], Some(&picks), false).unwrap();
    assert_eq!(there[0].paths, ["~/Sites/app/deep"]);
    let report = engine.restore(&id, &[], Some(&picks), Mode::Replace, false, &mut |_| {}).unwrap();
    assert_eq!((states(&report), report.sections[0].kept.len()), (vec![State::Restored], 1), "{report:?}");
    let read = |path: &str| fs::read_to_string(mac.home.join(path)).unwrap();
    assert_eq!([read(odd), read("Sites/app/deep/one.txt"), read("Sites/keep.txt")], ["odd", "one", "newer"]);
    assert_eq!(engine.browse(None, "nandu").unwrap().entries.len(), 1);
    assert_eq!(engine.browse(None, "KEEP").unwrap().entries.len(), 1);

    // Keys alone, where there was no folder, and what goes to another path.
    fs::remove_dir_all(mac.home.join(".ssh")).unwrap();
    let page = engine.open_files(&id, Id::Ssh, &mut |_| {}).unwrap();
    engine.restore(&id, &[], Some(&[page.entries[0].index]), Mode::Replace, false, &mut |_| {}).unwrap();
    let bits = |path: &str| fs::metadata(mac.home.join(path)).unwrap().permissions().mode() & 0o777;
    assert_eq!((bits(".ssh"), bits(".ssh/id_ed25519")), (0o700, 0o600));
    fs::remove_file(mac.home.join("Library/Application Support/Claude/a")).unwrap();
    engine.open_files(&id, Id::Claude, &mut |_| {}).unwrap();
    let found = engine.browse(None, "a").unwrap();
    let file = found.entries.iter().find(|one| one.inside == "ApplicationSupport/Claude").unwrap().index;
    assert!(engine.restore(&id, &[], Some(&[file]), Mode::Merge, false, &mut |_| {}).unwrap().is_whole());
    assert_eq!(read("Library/Application Support/Claude/a"), "a");
    engine.close_files();
    assert_eq!(engine.restore(&id, &[], Some(&[file]), Mode::Merge, false, &mut |_| {}).unwrap_err().code, "unread");
    assert!(no_stages(&mac.home));
}

#[test]
fn cleaning_moves_only_old_backups_to_the_trash() {
    let mac = Mac::new();
    let engine = mac.engine();
    let first = back_up(&engine, &[Id::Ssh, Id::Sites]).path.unwrap();
    back_up(&engine, &[Id::Ssh, Id::Desktop]);
    back_up(&engine, &[Id::Ssh]);
    engine.backups().unwrap();
    // Each one but the last has the only copy of something.
    assert!(engine.old_backups(1).is_empty());
    back_up(&engine, &[Id::Ssh, Id::Sites]);
    engine.backups().unwrap();
    let old: Vec<_> = engine.old_backups(1).into_iter().map(|one| one.id).collect();
    assert_eq!(old.len(), 2);
    assert_eq!(engine.clean(1, &["made up".into()]).unwrap().moved, 0);
    let cleaned = engine.clean(1, &old).unwrap();
    assert!(cleaned.moved == 2 && cleaned.failed.is_none());
    assert!(!first.exists() && names(&mac.home.join(".Trash")).len() == 2);
    assert_eq!(engine.backups().unwrap().len(), 2);

    // Without Trash nothing is deleted.
    let mut tools = closed();
    tools.trash = |_, _| Err(crate::error::AppError::new("no_trash", ""));
    let engine = mac.engine_with(tools);
    back_up(&engine, &[Id::Ssh, Id::Sites, Id::Desktop]);
    engine.backups().unwrap();
    let old: Vec<_> = engine.old_backups(1).into_iter().map(|one| one.id).collect();
    let cleaned = engine.clean(1, &old).unwrap();
    assert_eq!((cleaned.moved, cleaned.failed.unwrap().code), (0, "no_trash"));
    assert_eq!(engine.backups().unwrap().len(), 3);
}

#[test]
fn remembers_what_it_did() {
    let mac = Mac::new();
    let engine = mac.engine();
    back_up(&engine, &[Id::Ssh]);
    restore(&engine, &[Id::Ssh], Mode::Check, false);
    let again = Engine::new(Place::fictional(&mac.home).unwrap(), closed());
    let events = again.history();
    assert_eq!(events.iter().map(|one| one.job).collect::<Vec<_>>(), [crate::history::Job::Check, crate::history::Job::Backup]);
    assert_eq!(events[1].sections[0].state, State::Verified);
}

const PASSWORD: &str = "olas y ñandúes 2026";

#[test]
fn a_backup_with_password_goes_and_comes_back() {
    let mac = Mac::new();
    let engine = mac.engine();
    assert_eq!(engine.set_password("short").err().unwrap().code, "short_password");
    assert!(engine.set_password(PASSWORD).unwrap().encrypts);
    // It is only in the Keychain.
    let settings = mac.home.join("Library/Application Support/BackupVLv/settings.json");
    assert!(!fs::read_to_string(settings).unwrap().contains("olas"));

    let saved = back_up(&engine, &all());
    assert!(states(&saved).iter().all(|state| *state == State::Verified), "{saved:?}");
    let folder = saved.path.unwrap();
    for name in names(&folder) {
        assert!(name.ends_with(".tar.gz.age"), "{name}");
        assert!(fs::read(folder.join(&name)).unwrap().starts_with(b"age-encryption.org/v1\n-> scrypt "));
        assert_eq!(fs::metadata(folder.join(&name)).unwrap().permissions().mode() & 0o777, 0o600);
    }

    // On this Mac nobody asks for it.
    let backup = engine.backups().unwrap().remove(0);
    assert!(backup.encrypted);
    fs::remove_dir_all(mac.home.join("Sites")).unwrap();
    assert!(engine.existing(&backup.id, &[Id::Sites], None, false).unwrap().is_empty());
    let report = engine.restore(&backup.id, &[Id::Sites], None, Mode::Replace, false, &mut |_| {}).unwrap();
    assert_eq!(states(&report), [State::Restored]);
    assert_eq!(fs::read_to_string(mac.home.join("Sites/app/index.html")).unwrap(), "<p>hola");

    // Another Mac does not have it.
    let other = Mac::new();
    let engine = other.engine();
    let backup = engine.look_in(&folder).unwrap().remove(0);
    let ids = [Id::Ssh, Id::Desktop];
    assert_eq!(engine.existing(&backup.id, &ids, None, false).unwrap_err().code, "locked");
    assert_eq!(engine.open_files(&backup.id, Id::Ssh, &mut |_| {}).unwrap_err().code, "locked");
    assert_eq!(engine.restore(&backup.id, &ids, None, Mode::Check, false, &mut |_| {}).unwrap_err().code, "locked");
    assert!(!engine.is_running());
    assert_eq!(engine.unlock(&backup.id, &ids, "not this one".into()).unwrap_err().code, "wrong_password");
    engine.unlock(&backup.id, &ids, PASSWORD.into()).unwrap();
    assert_eq!(engine.open_files(&backup.id, Id::Desktop, &mut |_| {}).unwrap().entries.len(), 1);
    let report = engine.restore(&backup.id, &all(), None, Mode::Check, false, &mut |_| {}).unwrap();
    assert!(states(&report).iter().all(|state| *state == State::Good), "{report:?}");

    // One changed byte is enough to notice.
    let desktop = folder.join(names(&folder).into_iter().find(|name| name.starts_with("Desktop")).unwrap());
    let mut bytes = fs::read(&desktop).unwrap();
    let last = bytes.len() - 20;
    bytes[last] ^= 1;
    fs::write(&desktop, bytes).unwrap();
    let report = engine.restore(&backup.id, &[Id::Desktop], None, Mode::Replace, false, &mut |_| {}).unwrap();
    assert_eq!((states(&report), reasons(&report)), (vec![State::Failed], vec![Some("damaged")]));
    assert_eq!(fs::read_to_string(other.home.join("Desktop/nota.txt")).unwrap(), "hola");

    // If even its start is damaged, the other sections can still be restored.
    let first = folder.join(names(&folder).into_iter().find(|name| name.starts_with("Claudio")).unwrap());
    fs::write(first, "nothing").unwrap();
    let engine = other.engine();
    engine.look_in(&folder).unwrap();
    let ids = [Id::Claude, Id::Ssh];
    assert_eq!(engine.existing(&backup.id, &ids, None, false).unwrap_err().code, "locked");
    engine.unlock(&backup.id, &ids, PASSWORD.into()).unwrap();
    let report = engine.restore(&backup.id, &ids, None, Mode::Check, false, &mut |_| {}).unwrap();
    assert_eq!(report.sections.iter().filter(|one| one.state == State::Good).count(), 1);
    assert!(reasons(&report).contains(&Some("damaged")));
}

#[test]
fn never_saves_without_the_password_that_the_user_asked_for() {
    let mac = Mac::new();
    let engine = mac.engine();
    engine.set_password(PASSWORD).unwrap();
    fs::remove_file(mac.home.join(crate::DEMO_KEYCHAIN)).unwrap();
    assert_eq!(engine.back_up(&[Id::Ssh], &mut |_| {}).unwrap_err().code, "no_password");
    assert!(names(&mac.nas).is_empty());

    engine.set_password(PASSWORD).unwrap();
    let first = back_up(&engine, &[Id::Ssh]).path.unwrap();
    assert!(!engine.remove_password().unwrap().encrypts);
    // The same section without a password does not go next to the other one.
    assert_ne!(back_up(&engine, &[Id::Ssh]).path.unwrap(), first);
    let mut encrypted: Vec<_> = engine.backups().unwrap().iter().map(|one| one.encrypted).collect();
    encrypted.sort();
    assert_eq!(encrypted, [false, true]);

    // Two passwords in one folder: this Mac remembers both.
    engine.set_password("another password").unwrap();
    assert_eq!(back_up(&engine, &[Id::Desktop]).path.unwrap(), first);
    let id = engine.backups().unwrap().into_iter().find(|one| one.sections.as_ref().unwrap().len() == 2).unwrap().id;
    let both = [Id::Desktop, Id::Ssh];
    let report = engine.restore(&id, &both, None, Mode::Check, false, &mut |_| {}).unwrap();
    assert_eq!(states(&report), [State::Good, State::Good]);

    // Another one that knows only one of them: the other section says so, and then it asks.
    fs::remove_file(mac.home.join(crate::DEMO_KEYCHAIN)).unwrap();
    let engine = mac.engine();
    engine.backups().unwrap();
    engine.unlock(&id, &both, PASSWORD.into()).unwrap();
    let report = engine.restore(&id, &[Id::Ssh], None, Mode::Check, false, &mut |_| {}).unwrap();
    assert_eq!(states(&report), [State::Good]);
    assert_eq!(engine.restore(&id, &both, None, Mode::Check, false, &mut |_| {}).unwrap_err().code, "locked");
    engine.unlock(&id, &both, "another password".into()).unwrap();
    let report = engine.restore(&id, &both, None, Mode::Check, false, &mut |_| {}).unwrap();
    assert_eq!(states(&report), [State::Good, State::Good]);
}

#[test]
fn a_chosen_hard_link_comes_with_its_content() {
    let mac = Mac::new();
    put(mac.home.join("Sites/links/one"), "same");
    fs::hard_link(mac.home.join("Sites/links/one"), mac.home.join("Sites/links/two")).unwrap();
    let engine = mac.engine();
    back_up(&engine, &[Id::Sites]);
    let id = newest(&engine);
    for name in ["one", "two"] {
        engine.open_files(&id, Id::Sites, &mut |_| {}).unwrap();
        let page = engine.browse(None, name).unwrap();
        fs::remove_dir_all(mac.home.join("Sites")).unwrap();
        let report = engine.restore(&id, &[], Some(&[page.entries[0].index]), Mode::Replace, false, &mut |_| {}).unwrap();
        assert_eq!(states(&report), [State::Restored], "{report:?}");
        assert_eq!(names(&mac.home.join("Sites/links")), [name]);
        assert_eq!(fs::read_to_string(mac.home.join("Sites/links").join(name)).unwrap(), "same");
    }
}

#[test]
fn merging_in_a_folder_of_another_disk_keeps_the_older_ones_there() {
    let mac = Mac::new();
    let image = mac.nas.with_file_name("disk.dmg");
    let at = mac.nas.with_file_name("disk");
    let run = |args: &[&str]| Command::new("/usr/bin/hdiutil").args(args).output().unwrap().status.success();
    let (image, mount) = (image.to_str().unwrap(), at.to_str().unwrap());
    assert!(run(&["create", "-size", "20m", "-fs", "APFS", "-volname", "vlv-merge", image]));
    let engine = mac.engine();
    back_up(&engine, &[Id::Sites]);
    let id = newest(&engine);
    assert!(run(&["attach", image, "-mountpoint", mount, "-nobrowse"]));
    let there = at.join("Sites");
    put(there.join("app/index.html"), "older");
    let long_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(9999);
    fs::File::options().write(true).open(there.join("app/index.html")).unwrap().set_modified(long_ago).unwrap();
    fs::remove_dir_all(mac.home.join("Sites")).unwrap();
    symlink(&there, mac.home.join("Sites")).unwrap();
    let report = engine.restore(&id, &[Id::Sites], None, Mode::Merge, false, &mut |_| {}).unwrap();
    let new = fs::read_to_string(there.join("app/index.html")).unwrap();
    let kept = names(&at).into_iter().find(|name| name.starts_with("Sites.antes-"));
    let old = kept.map(|name| fs::read_to_string(at.join(name).join("app/index.html")).unwrap());
    assert!(run(&["detach", mount, "-force"]));
    assert_eq!((states(&report), new, old), (vec![State::Restored], "<p>hola".into(), Some("older".into())), "{report:?}");
}

#[test]
fn a_new_version_never_arrives_in_the_middle_of_something() {
    let mac = Mac::new();
    let engine = mac.engine();
    let mut refused = Vec::new();
    let during = &mut |_: &Progress| {
        refused.push(engine.replace_app(|| panic!("replaced during a backup")).unwrap_err().code);
    };
    let report = engine.back_up(&all(), during).unwrap();
    assert!(!refused.is_empty() && refused.iter().all(|code| *code == "busy"));
    assert!(states(&report).iter().all(|state| *state == State::Verified), "{report:?}");

    // One that fails leaves the app as it was.
    engine.replace_app(|| Err(crate::error::AppError::new("update", ""))).unwrap_err();
    back_up(&engine, &[Id::Ssh]);
    // While it is replaced, and until it closes, nothing starts.
    let refused = || assert_eq!(engine.back_up(&[Id::Ssh], &mut |_| {}).unwrap_err().code, "busy");
    let install = || {
        refused();
        Ok(())
    };
    engine.replace_app(install).unwrap();
    refused();
    assert!(!engine.is_running());
}

#[test]
fn settings_of_earlier_versions_look_for_updates() {
    let mac = Mac::new();
    put(mac.home.join("Library/Application Support/BackupVLv/settings.json"), r#"{ "openWhenDone": false }"#);
    let settings = crate::settings::load(&Place::fictional(&mac.home).unwrap()).unwrap().preferences;
    assert!(!settings.open_when_done && settings.auto_update);
}
