//! What only macOS knows. If something ever needs `unsafe`, it goes here.

use crate::backup::Open;
use crate::error::{AppError, Result};
use block2::RcBlock;
use objc2_app_kit::NSRunningApplication;
use objc2_foundation::{NSFileManager, NSString, NSURL};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationRequest, UNNotificationSound, UNUserNotificationCenter,
};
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

/// Some disks have no Trash, such as most of those in a network. Nothing is deleted then.
pub fn trash(path: &Path) -> Result<()> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    let moved = NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&url, None);
    moved.map_err(|error| AppError::new("no_trash", error.localizedDescription().to_string()))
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
