//! Runs the real executable as a watchdog.
//!
//! A stand-in process plays the dock. No test says that the taskbar is hidden, so the
//! real one is never touched. Restoration duties are observed separately in unit tests.

use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use garast::platform::watchdog::{Duty, Watchdog};

const EXE: &str = env!("CARGO_BIN_EXE_garast");

/// A process that waits until its input is closed.
struct StandIn(Child);

impl StandIn {
    fn new() -> Self {
        let child = Command::new("cmd.exe")
            .args(["/d", "/c", "pause"])
            .creation_flags(windows::Win32::System::Threading::CREATE_NO_WINDOW.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn();
        Self(child.unwrap())
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn the_watchdog_outlives_its_trampoline_and_ends_when_dismissed() {
    let dock = StandIn::new();
    let watchdog = Watchdog::start(Path::new(EXE), dock.0.id()).unwrap();
    // `start` returns after the trampoline has exited.
    assert!(watchdog.is_running());
    assert!(!watchdog.wait(200), "it keeps watching");
    watchdog.dismiss();
    assert!(watchdog.wait(5000), "it exits on request");
    assert!(!watchdog.is_running());
}

#[test]
fn a_program_that_is_no_watchdog_is_an_error() {
    let dock = StandIn::new();
    assert!(Watchdog::start(Path::new("C:\\missing\\nothing.exe"), dock.0.id()).is_err());
    assert!(Watchdog::start(Path::new("C:\\Windows\\System32\\where.exe"), dock.0.id()).is_err());
}

#[test]
fn a_dismissed_watchdog_leaves_the_desktop_alone() {
    let dock = StandIn::new();
    let watchdog = Watchdog::start(Path::new(EXE), dock.0.id()).unwrap();
    watchdog.set(Duty::Animation, false);
    watchdog.set(Duty::Taskbar, false);
    watchdog.dismiss();
    drop(dock);
    assert!(watchdog.wait(5000));
}
