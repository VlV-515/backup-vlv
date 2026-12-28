//! What only macOS knows. If something ever needs `unsafe`, it goes here.

use objc2_app_kit::NSRunningApplication;
use objc2_foundation::NSString;
use std::process::{Child, Command, Stdio};

const BRAVE: &str = "com.brave.Browser";

pub fn is_brave_open() -> bool {
    !NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(BRAVE)).is_empty()
}

/// Like its own menu does: Brave can still ask something.
pub fn quit_brave() {
    for app in NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(BRAVE)) {
        app.terminate();
    }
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
