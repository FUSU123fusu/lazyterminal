//! Persistent user config stored as TOML in `~/.lazyterminal/config.toml`.
//!
//! This module provides a single [`UserConfig`] struct with round-trip
//! serialization (TOML ↔ in-memory) and sensible defaults for missing fields.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::fsx;

/// User-facing configuration persisted across sessions.
///
/// Every field is optional or has a sensible default so that partial / missing
/// files degrade gracefully.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
pub struct UserConfig {
    /// Interface language override (e.g. `"en"`, `"zh-CN"`).
    pub lang: Option<String>,

    /// Mirror strategy name (`"direct"`, `"mirror-first"`, `"test-it"`).
    pub mirror_strategy: Option<String>,

    /// List of user-selected font names (e.g. `["JetBrainsMono"]`).
    #[serde(default)]
    pub selected_fonts: Vec<String>,

    /// Last-chosen prompt engine (e.g. `"oh-my-posh"`, `"starship"`).
    pub last_engine: Option<String>,

    /// Last-chosen preset name within the selected engine.
    pub last_preset: Option<String>,

    /// List of selected CLI tool names (e.g. `["lazygit", "btop"]`).
    #[serde(default)]
    pub selected_tools: Vec<String>,
}

// ── helpers ────────────────────────────────────────────────────────────────

/// Full path to the config file.
fn config_path() -> Option<PathBuf> {
    fsx::app_data_dir().map(|d| d.join("config.toml"))
}

/// Load config from `~/.lazyterminal/config.toml`.
///
/// Returns [`UserConfig::default()`] when:
/// - the file does not exist
/// - the file is empty
/// - the file contains malformed TOML (silently falls back to defaults)
pub fn load() -> io::Result<UserConfig> {
    let path = match config_path() {
        Some(p) => p,
        None => return Ok(UserConfig::default()),
    };

    let content = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(UserConfig::default()),
        Err(e) => return Err(e),
    };

    if content.trim().is_empty() {
        return Ok(UserConfig::default());
    }

    // Partial parse: missing fields get defaults from `#[serde(default)]`.
    match toml::from_str::<UserConfig>(&content) {
        Ok(cfg) => Ok(cfg),
        Err(_) => Ok(UserConfig::default()),
    }
}

/// Load config from an arbitrary path. Behaves identically to [`load`] but
/// uses the given path instead of the default `~/.lazyterminal/config.toml`.
pub fn load_from(path: &Path) -> io::Result<UserConfig> {
    let content = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(UserConfig::default()),
        Err(e) => return Err(e),
    };

    if content.trim().is_empty() {
        return Ok(UserConfig::default());
    }

    match toml::from_str::<UserConfig>(&content) {
        Ok(cfg) => Ok(cfg),
        Err(_) => Ok(UserConfig::default()),
    }
}

/// Save config to `~/.lazyterminal/config.toml`, creating parent dirs.
pub fn save(config: &UserConfig) -> io::Result<()> {
    let path =
        config_path().ok_or_else(|| io::Error::other("cannot determine app data directory"))?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let toml_str = toml::to_string_pretty(config)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    fs::write(&path, toml_str)
}

/// Helper: run a closure with `~/.lazyterminal` redirected to a temporary
/// directory. The closure receives the temp dir path.
#[cfg(test)]
pub(crate) fn with_temp_home(f: impl FnOnce(&PathBuf)) {
    use std::env;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Mutex;
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    /// Serialise access to the process-global `LAZYTERMINAL_CONFIG_DIR` env var.
    static ENV_MUTEX: Mutex<()> = Mutex::new(());
    let _guard = ENV_MUTEX.lock().unwrap();

    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = env::temp_dir().join(format!("lazyterminal_test_{}_{}", std::process::id(), id));
    let _ = fs::remove_dir_all(&tmp);
    let home = tmp.join("home");
    fs::create_dir_all(&home).unwrap();

    let lazy_dir = home.join(".lazyterminal");
    fs::create_dir_all(&lazy_dir).unwrap();

    // Override config dir via env var so `fsx::app_data_dir()` picks it up
    // (works on all platforms, including Windows where `dirs::home_dir()`
    // uses `SHGetKnownFolderPath` and ignores `USERPROFILE`).
    let old_config_dir = env::var_os("LAZYTERMINAL_CONFIG_DIR");
    env::set_var("LAZYTERMINAL_CONFIG_DIR", &lazy_dir);

    f(&lazy_dir);

    // Restore env.
    if let Some(d) = old_config_dir {
        env::set_var("LAZYTERMINAL_CONFIG_DIR", d);
    } else {
        env::remove_var("LAZYTERMINAL_CONFIG_DIR");
    }

    let _ = fs::remove_dir_all(&tmp);
}

// ── tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roundtrip() {
        with_temp_home(|_| {
            let cfg = UserConfig {
                lang: Some("zh-CN".into()),
                mirror_strategy: Some("mirror-first".into()),
                selected_fonts: vec!["JetBrainsMono".into(), "FiraCode".into()],
                last_engine: Some("starship".into()),
                last_preset: Some("pastel-powerline".into()),
                selected_tools: vec!["lazygit".into(), "btop".into()],
            };

            save(&cfg).unwrap();
            let loaded = load().unwrap();

            // Compare field by field for clarity.
            assert_eq!(loaded.lang, cfg.lang);
            assert_eq!(loaded.mirror_strategy, cfg.mirror_strategy);
            assert_eq!(loaded.selected_fonts, cfg.selected_fonts);
            assert_eq!(loaded.last_engine, cfg.last_engine);
            assert_eq!(loaded.last_preset, cfg.last_preset);
            assert_eq!(loaded.selected_tools, cfg.selected_tools);
        });
    }

    #[test]
    fn test_empty_file_defaults() {
        with_temp_home(|dir| {
            // Write an empty file.
            let path = dir.join("config.toml");
            fs::write(&path, "").unwrap();

            let cfg = load().unwrap();
            assert_eq!(cfg.lang, None);
            assert_eq!(cfg.mirror_strategy, None);
            assert!(cfg.selected_fonts.is_empty());
            assert_eq!(cfg.last_engine, None);
            assert_eq!(cfg.last_preset, None);
            assert!(cfg.selected_tools.is_empty());
        });
    }

    #[test]
    fn test_missing_file_defaults() {
        with_temp_home(|_| {
            // Don't create config.toml at all.
            let cfg = load().unwrap();
            assert_eq!(cfg.lang, None);
            assert_eq!(cfg.mirror_strategy, None);
            assert!(cfg.selected_fonts.is_empty());
            assert_eq!(cfg.last_engine, None);
            assert_eq!(cfg.last_preset, None);
            assert!(cfg.selected_tools.is_empty());
        });
    }

    #[test]
    fn test_partial_config() {
        with_temp_home(|dir| {
            // Only set a couple of fields.
            let path = dir.join("config.toml");
            fs::write(
                &path,
                r#"lang = "en"
last_engine = "oh-my-posh"
"#,
            )
            .unwrap();

            let cfg = load().unwrap();
            assert_eq!(cfg.lang, Some("en".into()));
            assert_eq!(cfg.last_engine, Some("oh-my-posh".into()));
            // Unset fields should be defaulted.
            assert_eq!(cfg.mirror_strategy, None);
            assert!(cfg.selected_fonts.is_empty());
            assert_eq!(cfg.last_preset, None);
            assert!(cfg.selected_tools.is_empty());
        });
    }
}
