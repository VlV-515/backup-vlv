//! A backup with password that the app made once, kept here so that later versions still open it.
//! The rescue script restores it with the program of the app. Everything in it is fictional.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const BACKUP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/27DIC2026");
const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../rescue/respaldo-mac.sh");
const PROGRAM: &str = env!("CARGO_BIN_EXE_backup-vlv");
const PASSWORD: &str = "olas y ñandúes 2026";

fn run(command: &mut Command, input: &str) -> Output {
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    // It can end before reading all of it.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

fn rescue(home: &Path, into: &Path, backup: &Path, input: &str) -> Output {
    let mut script = Command::new("/bin/bash");
    script.arg(SCRIPT).arg("restaurar").arg(backup).arg("--destino").arg(into).arg("--si");
    script.env("HOME", home).env("LC_ALL", "en_US.UTF-8").env("BACKUP_VLV", PROGRAM);
    run(&mut script, input)
}

#[test]
fn the_rescue_script_opens_a_backup_with_password() {
    let folder = tempfile::tempdir().unwrap();
    let (home, into) = (folder.path().join("home"), folder.path().join("restored"));
    std::fs::create_dir(&home).unwrap();

    // The second try is the good one.
    let output = rescue(&home, &into, BACKUP.as_ref(), &format!("wrong one\n{PASSWORD}\n"));
    let said = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(output.status.success(), "{said}");
    assert!(!said.contains(PASSWORD));
    assert_eq!(std::fs::read_to_string(into.join("Desktop/nota.txt")).unwrap(), "hola\n");
    assert_eq!(std::fs::read_to_string(into.join("Work/Películas/a.txt")).unwrap(), "own\n");

    let nowhere = folder.path().join("nowhere");
    let output = rescue(&home, &nowhere, BACKUP.as_ref(), "a\nb\nc\n");
    assert!(!output.status.success());
    assert!(!nowhere.join("Desktop").exists());
}

#[test]
fn a_changed_archive_restores_nothing_of_its_section() {
    let folder = tempfile::tempdir().unwrap();
    let (home, into, copy) = (folder.path().join("home"), folder.path().join("restored"), folder.path().join("27DIC2026"));
    for path in [&home, &copy] {
        std::fs::create_dir(path).unwrap();
    }
    for file in std::fs::read_dir(BACKUP).unwrap().map(|entry| entry.unwrap()) {
        let mut bytes = std::fs::read(file.path()).unwrap();
        if file.file_name().to_string_lossy().starts_with("Desktop") {
            let last = bytes.len() - 20;
            bytes[last] ^= 1;
        }
        std::fs::write(copy.join(file.file_name()), bytes).unwrap();
    }
    let output = rescue(&home, &into, &copy, &format!("{PASSWORD}\n"));
    assert!(!output.status.success());
    assert!(!into.join("Desktop").exists());
    assert!(into.join("Work/Películas/a.txt").exists());
}

#[test]
fn decrypts_only_with_the_password() {
    let desktop = Path::new(BACKUP).join("Desktop-27DIC2026.tar.gz.age");
    let decrypt = |input: &str| run(Command::new(PROGRAM).arg("--decrypt").arg(&desktop), input);
    let good = decrypt(PASSWORD);
    assert!(good.status.success() && good.stdout.starts_with(&[0x1f, 0x8b]));
    let bad = decrypt("not this one\n");
    assert_eq!((bad.status.code(), bad.stdout.len()), (Some(1), 0));
}
