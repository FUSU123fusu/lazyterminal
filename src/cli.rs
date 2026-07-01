//! CLI argument parsing for lazyterminal using clap.

use std::path::PathBuf;

use clap::Parser;

/// An interactive TUI tool to beautify your terminal: fonts, prompt engines,
/// and a curated CLI toolset.
#[derive(Parser, Debug, Clone)]
#[command(name = "lazyterminal", version, about)]
pub struct Cli {
    /// Skip all side effects; print what would happen and exit.
    #[arg(long)]
    pub dry_run: bool,

    /// Disable colored output.
    #[arg(long)]
    pub no_color: bool,

    /// Path to a config file.
    #[arg(long)]
    pub config: Option<PathBuf>,

    /// Skip the mirror-probe step and use direct GitHub downloads.
    #[arg(long)]
    pub skip_mirror_probe: bool,

    /// Override the interface language (e.g. "en", "zh-CN").
    #[arg(short = 'l', long)]
    pub lang: Option<String>,
}

/// Parse command-line arguments.
#[expect(dead_code)]
pub fn parse() -> Cli {
    Cli::parse()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_help_output() {
        let result = Cli::try_parse_from(&["lazyterminal", "--help"]);
        assert!(result.is_err()); // clap exits with code 0 on --help (prints to stdout)
    }

    #[test]
    fn test_version_output() {
        let result = Cli::try_parse_from(&["lazyterminal", "--version"]);
        assert!(result.is_err()); // clap exits with code 0 on --version
    }

    #[test]
    fn test_dry_run_flag() {
        let cli = Cli::try_parse_from(&["lazyterminal", "--dry-run"]).unwrap();
        assert!(cli.dry_run);
    }

    #[test]
    fn test_no_color_flag() {
        let cli = Cli::try_parse_from(&["lazyterminal", "--no-color"]).unwrap();
        assert!(cli.no_color);
    }

    #[test]
    fn test_config_option() {
        let cli = Cli::try_parse_from(&["lazyterminal", "--config", "/tmp/config.toml"]).unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("/tmp/config.toml")));
    }

    #[test]
    fn test_skip_mirror_probe_flag() {
        let cli = Cli::try_parse_from(&["lazyterminal", "--skip-mirror-probe"]).unwrap();
        assert!(cli.skip_mirror_probe);
    }

    #[test]
    fn test_lang_option_short() {
        let cli = Cli::try_parse_from(&["lazyterminal", "-l", "zh-CN"]).unwrap();
        assert_eq!(cli.lang, Some("zh-CN".to_string()));
    }

    #[test]
    fn test_lang_option_long() {
        let cli = Cli::try_parse_from(&["lazyterminal", "--lang", "en"]).unwrap();
        assert_eq!(cli.lang, Some("en".to_string()));
    }

    #[test]
    fn test_default_values() {
        let cli = Cli::try_parse_from(&["lazyterminal"]).unwrap();
        assert!(!cli.dry_run, "dry_run should default to false");
        assert!(!cli.no_color, "no_color should default to false");
        assert!(cli.config.is_none(), "config should default to None");
        assert!(
            !cli.skip_mirror_probe,
            "skip_mirror_probe should default to false"
        );
        assert!(cli.lang.is_none(), "lang should default to None");
    }
}
