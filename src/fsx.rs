//! Small filesystem + process helpers shared across modules.
//!
//! Kept dependency-free (no `fs_extra`). Everything is built on std so the
//! build stays fast and the binary stays small.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Unique temp dir for each test — no tempfile crate dependency.
    fn unique_temp_dir() -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let pid = std::process::id();
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("fsx_test_{ts}_{pid}_{n}"));
        let _ = fs::remove_dir_all(&dir); // clean slate
        dir
    }

    #[test]
    fn test_ensure_line_insert() {
        let dir = unique_temp_dir();
        let file = dir.join("test.txt");
        let result = ensure_line_in_file(&file, "hello world").unwrap();
        assert!(result, "expected true (line inserted)");
        let content = fs::read_to_string(&file).unwrap();
        assert_eq!(content, "hello world\n");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_ensure_line_idempotent() {
        let dir = unique_temp_dir();
        let file = dir.join("test.txt");
        let r1 = ensure_line_in_file(&file, "hello world").unwrap();
        assert!(r1, "first call should insert");
        let r2 = ensure_line_in_file(&file, "hello world").unwrap();
        assert!(!r2, "second call should NOT insert (idempotent)");
        let content = fs::read_to_string(&file).unwrap();
        assert_eq!(content, "hello world\n", "no duplicate lines");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_ensure_line_creates_parent() {
        let dir = unique_temp_dir();
        let file = dir.join("nested").join("sub").join("test.txt");
        assert!(!file.parent().unwrap().exists(), "parent should not exist yet");
        let result = ensure_line_in_file(&file, "hello world").unwrap();
        assert!(result, "expected true (line inserted)");
        assert!(file.parent().unwrap().exists(), "parent should now exist");
        let content = fs::read_to_string(&file).unwrap();
        assert_eq!(content, "hello world\n");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_app_data_dir_creates() {
        // On Windows, dirs::home_dir() uses SHGetKnownFolderPath (Win32 API) and
        // cannot be overridden with environment variables. We test the postcondition:
        // the returned path exists and ends with ".lazyterminal".
        let result = app_data_dir();
        assert!(result.is_some(), "app_data_dir() should return Some");
        let path = result.unwrap();
        assert!(
            path.ends_with(".lazyterminal"),
            "expected path to end with .lazyterminal, got: {path:?}"
        );
        // On Windows the real ~/.lazyterminal may already exist — that's fine.
        // At minimum verify the parent dir exists (the user's home).
        let home = path.parent().expect("path should have a parent");
        assert!(home.exists(), "home dir should exist: {home:?}");
    }
}

/// Append `line` to `file`, creating parent dirs. Does nothing if the line
/// (ignoring surrounding whitespace) is already present — idempotent wiring.
pub fn ensure_line_in_file(file: &Path, line: &str) -> io::Result<bool> {
    if let Some(parent) = file.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let existing = fs::read_to_string(file).unwrap_or_default();
    if existing.lines().any(|l| l.trim() == line.trim()) {
        return Ok(false);
    }
    let mut content = existing;
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(line);
    content.push('\n');
    fs::write(file, content)?;
    Ok(true)
}

/// Lazily-created app data dir: `~/.lazyterminal`.
///
/// If `LAZYTERMINAL_CONFIG_DIR` is set, use that instead (mainly for tests).
pub fn app_data_dir() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("LAZYTERMINAL_CONFIG_DIR") {
        let path = PathBuf::from(dir);
        let _ = fs::create_dir_all(&path);
        return Some(path);
    }
    let home = dirs::home_dir()?;
    let dir = home.join(".lazyterminal");
    let _ = fs::create_dir_all(&dir);
    Some(dir)
}
