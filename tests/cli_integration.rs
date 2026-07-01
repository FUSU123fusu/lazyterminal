//! End-to-end integration tests for CLI argument parsing.
//!
//! These tests invoke the compiled binary with `std::process::Command` and
//! verify that `--help`, `--version`, `--dry-run`, and `--lang` behave
//! correctly.
//!
//! Tests that involve the TUI (--dry-run, --lang) spawn the process with a
//! timeout because the binary blocks waiting for terminal input.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::Duration;

/// Path to the compiled `lazyterminal` binary, injected by Cargo at build time.
const BIN: &str = env!("CARGO_BIN_EXE_lazyterminal");

/// Helper: run a quick command that exits immediately (--help / --version).
fn run_quick(args: &[&str]) -> (String, String, i32) {
    let output = Command::new(BIN)
        .args(args)
        .output()
        .expect("failed to run lazyterminal binary");

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let code = output.status.code().unwrap_or(-1);

    (stdout, stderr, code)
}

/// Helper: spawn a TUI command, wait briefly, then kill it.
/// Returns (stdout_so_far, stderr_so_far, was_killed).
fn run_tui_and_kill(args: &[&str]) -> (String, String, bool) {
    let mut child = Command::new(BIN)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null())
        .spawn()
        .expect("failed to spawn lazyterminal binary");

    // Give the binary a moment to start the TUI and block.
    std::thread::sleep(Duration::from_millis(500));

    let was_alive = match child.try_wait() {
        Ok(Some(_)) => false, // exited already
        _ => true,            // still running (expected — TUI blocks)
    };

    // Kill the process.
    let _ = child.kill();
    let _ = child.wait();

    let mut stdout_buf = Vec::new();
    let mut stderr_buf = Vec::new();
    if let Some(ref mut o) = child.stdout {
        let _ = o.read_to_end(&mut stdout_buf);
    }
    if let Some(ref mut e) = child.stderr {
        let _ = e.read_to_end(&mut stderr_buf);
    }

    let stdout = String::from_utf8_lossy(&stdout_buf).to_string();
    let stderr = String::from_utf8_lossy(&stderr_buf).to_string();

    (stdout, stderr, was_alive)
}

#[test]
fn test_help_output() {
    let (stdout, stderr, code) = run_quick(&["--help"]);

    assert_eq!(code, 0, "--help should exit with code 0");
    assert!(
        stderr.is_empty() || stderr.contains("help"),
        "stderr should be empty or contain help-related messages: {stderr}"
    );

    // --help must describe every CLI option.
    assert!(
        stdout.contains("--dry-run"),
        "stdout should mention --dry-run"
    );
    assert!(
        stdout.contains("--no-color"),
        "stdout should mention --no-color"
    );
    assert!(
        stdout.contains("--config"),
        "stdout should mention --config"
    );
    assert!(
        stdout.contains("--version"),
        "stdout should mention --version"
    );
    assert!(stdout.contains("--lang"), "stdout should mention --lang");
    assert!(
        stdout.contains("--skip-mirror-probe"),
        "stdout should mention --skip-mirror-probe"
    );
}

#[test]
fn test_version_output() {
    let (stdout, stderr, code) = run_quick(&["--version"]);

    assert_eq!(code, 0, "--version should exit with code 0");
    assert!(
        stderr.is_empty() || stderr.contains("version"),
        "stderr should be empty or contain version messages: {stderr}"
    );

    // Version string must contain the binary name and version.
    assert!(
        stdout.contains("lazyterminal"),
        "stdout should contain 'lazyterminal', got: {stdout}"
    );
    assert!(
        stdout.contains("0.1.0"),
        "stdout should contain version '0.1.0', got: {stdout}"
    );
}

#[test]
fn test_dry_run_flag() {
    let (stdout, stderr, was_alive) = run_tui_and_kill(&["--dry-run"]);

    // The binary should enter the TUI loop and block (not crash).
    assert!(
        was_alive,
        "binary should enter the TUI loop and block, not exit immediately"
    );

    // There should be no panic or unwrap failure in the output.
    let combined = format!("{stdout} {stderr}");
    assert!(
        !combined.contains("panicked"),
        "should not panic, got: {combined}"
    );
}

#[test]
fn test_invalid_lang() {
    let (stdout, stderr, was_alive) = run_tui_and_kill(&["--lang", "invalid"]);

    // The binary should enter the TUI loop and block (not crash), because
    // Lang::classify("invalid") returns None and the program proceeds to
    // the TUI with the default language.
    assert!(
        was_alive,
        "binary should enter the TUI loop and block, not exit immediately"
    );

    // There should be no panic.
    let combined = format!("{stdout} {stderr}");
    assert!(
        !combined.contains("panicked"),
        "should not panic, got: {combined}"
    );
}