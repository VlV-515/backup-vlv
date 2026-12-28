//! What only macOS knows. If something ever needs `unsafe`, it goes here.

use crate::backup::Open;
use objc2_app_kit::NSRunningApplication;
use objc2_foundation::NSString;
use serde::Deserialize;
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
