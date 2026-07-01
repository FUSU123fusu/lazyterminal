//! End-to-end integration tests for TOML config persistence.
//!
//! All tests operate on temporary directories via `LAZYTERMINAL_CONFIG_DIR` so
//! real `~/.lazyterminal` is never touched.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use lazyterminal::config::{load, save, UserConfig};

/// Serialise access to the process-global `LAZYTERMINAL_CONFIG_DIR` env var so
/// parallel test execution doesn't clobber each other.
static ENV_MUTEX: Mutex<()> = Mutex::new(());
static DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Run `f` with `LAZYTERMINAL_CONFIG_DIR` pointing at a fresh temporary
/// directory. The directory is cleaned up after `f` returns.
fn with_temp_home(f: impl FnOnce(PathBuf)) {
    let _guard = ENV_MUTEX.lock().unwrap();

    let pid = std::process::id();
    let seq = DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("lazyterminal_cfg_int_{pid}_{seq}"));
    let _ = fs::remove_dir_all(&tmp);

    let config_dir = tmp.join(".lazyterminal");
    fs::create_dir_all(&config_dir).unwrap();

    let previous = std::env::var_os("LAZYTERMINAL_CONFIG_DIR");
    std::env::set_var("LAZYTERMINAL_CONFIG_DIR", &config_dir);

    f(config_dir.clone());

    // Restore env var.
    if let Some(d) = previous {
        std::env::set_var("LAZYTERMINAL_CONFIG_DIR", d);
    } else {
        std::env::remove_var("LAZYTERMINAL_CONFIG_DIR");
    }

    let _ = fs::remove_dir_all(&tmp);
}

// ── tests ───────────────────────────────────────────────────────────────────

#[test]
fn test_save_and_load_roundtrip() {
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

        assert_eq!(loaded.lang, cfg.lang);
        assert_eq!(loaded.mirror_strategy, cfg.mirror_strategy);
        assert_eq!(loaded.selected_fonts, cfg.selected_fonts);
        assert_eq!(loaded.last_engine, cfg.last_engine);
        assert_eq!(loaded.last_preset, cfg.last_preset);
        assert_eq!(loaded.selected_tools, cfg.selected_tools);
    });
}

#[test]
fn test_missing_config_defaults() {
    with_temp_home(|_| {
        // Don't create config.toml at all — should return defaults.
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
fn test_corrupt_config_graceful() {
    with_temp_home(|config_dir| {
        // Write invalid TOML to the config file.
        let path = config_dir.join("config.toml");
        fs::write(&path, "this is not valid TOML [[[ garbage").unwrap();

        let cfg = load().unwrap();

        // Should gracefully fall back to defaults.
        assert_eq!(cfg.lang, None);
        assert_eq!(cfg.mirror_strategy, None);
        assert!(cfg.selected_fonts.is_empty());
        assert_eq!(cfg.last_engine, None);
        assert_eq!(cfg.last_preset, None);
        assert!(cfg.selected_tools.is_empty());
    });
}