//! What only macOS knows. If something ever needs `unsafe`, it goes here.

use crate::backup::Open;
use crate::error::{AppError, Result};
use block2::RcBlock;
use objc2_app_kit::NSRunningApplication;
use objc2_foundation::{NSFileManager, NSString, NSURL};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationRequest, UNNotificationSound, UNUserNotificationCenter,
};
use security_framework::passwords;
use serde::Deserialize;
use std::path::Path;
use std::process::{Child, Command, Stdio};

const BRAVE: &str = "com.brave.Browser";
const CLAUDE: &str = "com.anthropic.claudefordesktop";

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Program {
    Brave,
    Claude,
}

fn is_open(bundle: &str) -> bool {
    !NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(bundle)).is_empty()
}

pub fn open() -> Open {
    let terminal = Command::new("/usr/bin/pgrep").args(["-x", "claude"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    Open { brave: is_open(BRAVE), claude: is_open(CLAUDE), claude_code: terminal.is_ok_and(|status| status.success()) }
}

/// Like its own menu does: it can still ask something.
pub fn quit(program: Program) {
    let bundle = match program {
        Program::Brave => BRAVE,
        Program::Claude => CLAUDE,
    };
    for app in NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(bundle)) {
        app.terminate();
    }
}

/// The two ways of writing the same accents: with the letter, and apart from it.
pub fn spellings(text: &str) -> [String; 2] {
    let text = NSString::from_str(text);
    [text.precomposedStringWithCanonicalMapping().to_string(), text.decomposedStringWithCanonicalMapping().to_string()]
}

/// Some disks have no Trash, such as most of those in a network. Nothing is deleted then.
pub fn trash(path: &Path) -> Result<()> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    let moved = NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&url, None);
    moved.map_err(|error| AppError::new("no_trash", error.localizedDescription().to_string()))
}

/// The only thing that the app keeps in the Keychain. The test uses another name.
const SERVICE: &str = if cfg!(test) { "dev.vlv.backupvlv.test" } else { "dev.vlv.backupvlv" };
const ACCOUNT: &str = "backups";
const NOT_FOUND: i32 = -25300;

fn keychain(error: security_framework::base::Error) -> AppError {
    AppError::new("keychain", error.to_string())
}

pub fn read_passwords() -> Result<Option<String>> {
    match passwords::get_generic_password(SERVICE, ACCOUNT) {
        Ok(text) => String::from_utf8(text).map(Some).map_err(|e| AppError::new("keychain", e.to_string())),
        Err(error) if error.code() == NOT_FOUND => Ok(None),
        Err(error) => Err(keychain(error)),
    }
}

pub fn keep_passwords(text: &str) -> Result<()> {
    passwords::set_generic_password(SERVICE, ACCOUNT, text.as_bytes()).map_err(keychain)
}

/// macOS asks only the first time. Only for a packaged app: without a bundle, macOS closes the program.
pub fn ask_to_notify() {
    let options = UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound;
    let done = RcBlock::new(|_, _| {});
    UNUserNotificationCenter::currentNotificationCenter().requestAuthorizationWithOptions_completionHandler(options, &done);
}

/// If the user did not allow it, nothing appears. Also only for a packaged app.
pub fn notify(title: &str, text: &str) {
    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(title));
    content.setBody(&NSString::from_str(text));
    content.setSound(Some(&UNNotificationSound::defaultSound()));
    let request = UNNotificationRequest::requestWithIdentifier_content_trigger(&NSString::from_str("done"), &content, None);
    UNUserNotificationCenter::currentNotificationCenter().addNotificationRequest_withCompletionHandler(&request, None);
}

/// The Mac does not go to sleep while this is alive.
pub struct Awake(Option<Child>);

impl Awake {
    pub fn new() -> Self {
        let mut command = Command::new("/usr/bin/caffeinate");
        // `-w`: it also ends if the app disappears.
        command.args(["-i", "-s", "-w", &std::process::id().to_string()]);
        Self(command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok())
    }
}

impl Drop for Awake {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn forget() {
        let _ = passwords::delete_generic_password(SERVICE, ACCOUNT);
        assert_eq!(read_passwords().unwrap(), None);
    }

    /// It uses the real Keychain, so only by hand: `cargo test keychain -- --ignored`.
    #[test]
    #[ignore]
    fn the_keychain_keeps_and_forgets() {
        forget();
        for text in ["olas y ñandúes", "another one"] {
            keep_passwords(text).unwrap();
            assert_eq!(read_passwords().unwrap().as_deref(), Some(text));
        }
        forget();
    }
}
