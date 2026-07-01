//! Environment detection: OS, architecture, terminal emulator, and shell.
//!
//! All detection is best-effort. `unknown` is a valid value — the wizard must
//! degrade gracefully rather than panic when something can't be detected.

use std::env;
use std::path::PathBuf;

use crate::catalog::ShellKind;

/// A coarse classification of the host operating system. Drives which package
/// managers and install idioms are offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Windows,
    Macos,
    Linux(LinuxDistro),
    Unknown,
}

/// The Linux distributions we can route package-manager commands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxDistro {
    Debian, // Debian / Ubuntu / Mint / Pop!
    Fedora, // Fedora / RHEL / CentOS / Rocky
    Arch,   // Arch / Manjaro / Endeavour
    Alpine,
    OpenSuse, // openSUSE / SLE
    Other,
}

/// Best-effort environment snapshot built once at startup.
#[derive(Debug, Clone)]
pub struct Environment {
    pub os: Os,
    pub arch: String,
    pub terminal: String,
    pub shell: ShellKind,
    pub shell_config_path: Option<PathBuf>,
    pub home: Option<PathBuf>,
}

impl Environment {
    /// Probe the environment. Pure reads, no network.
    pub fn detect() -> Self {
        let os = detect_os();
        let arch = env::consts::ARCH.to_string();
        let terminal_program = env::var("TERM_PROGRAM")
            .or_else(|_| env::var("TERMINAL_EMULATOR"))
            .unwrap_or_default();
        let terminal = env::var("TERM_PROGRAM_VERSION")
            .ok()
            .map(|v| format!("{terminal_program} {v}"))
            .unwrap_or_else(|| detect_terminal_name(&terminal_program));
        let shell = detect_shell(&os);
        let home = dirs::home_dir();
        let shell_config_path = shell.config_path(&home);

        Environment {
            os,
            arch,
            terminal,
            shell,
            shell_config_path,
            home,
        }
    }

    /// Human-readable one-liner for the header (localized).
    pub fn summary(&self, lang: crate::i18n::Lang) -> String {
        use crate::i18n::Text;
        let os_label = match &self.os {
            Os::Windows => Text::OsWindows.render(lang),
            Os::Macos => Text::OsMacos.render(lang),
            Os::Linux(d) => Text::OsLinux(format!("{:?}", d).to_lowercase()).render(lang),
            Os::Unknown => Text::OsUnknown.render(lang),
        };
        format!(
            "{} · {} · {} · {}",
            os_label,
            self.terminal,
            self.shell.label_i18n(lang),
            self.arch
        )
    }
}

fn detect_os() -> Os {
    if cfg!(target_os = "windows") {
        Os::Windows
    } else if cfg!(target_os = "macos") {
        Os::Macos
    } else if cfg!(target_os = "linux") {
        Os::Linux(detect_linux_distro())
    } else {
        Os::Unknown
    }
}

fn detect_linux_distro() -> LinuxDistro {
    // /etc/os-release is the freedesktop-standard way to identify a distro.
    if let Ok(content) = std::fs::read_to_string("/etc/os-release") {
        return parse_os_release(&content);
    }
    LinuxDistro::Other
}

/// Parse the content of `/etc/os-release` into a [`LinuxDistro`].
///
/// Extracted as a pure function for testability. See `test_linux_distro_parsing`.
fn parse_os_release(content: &str) -> LinuxDistro {
    let id = content
        .lines()
        .find_map(|l| {
            l.strip_prefix("ID=")
                .map(|v| v.trim_matches('"').to_lowercase())
        })
        .unwrap_or_default();
    let id_like = content.lines().find_map(|l| {
        l.strip_prefix("ID_LIKE=")
            .map(|v| v.trim_matches('"').to_lowercase())
    });

    let family = format!("{id} {}", id_like.unwrap_or_default());

    if family.contains("debian")
        || family.contains("ubuntu")
        || family.contains("mint")
        || family.contains("pop")
    {
        return LinuxDistro::Debian;
    }
    if family.contains("fedora")
        || family.contains("rhel")
        || family.contains("centos")
        || family.contains("rocky")
        || family.contains("amzn")
    {
        return LinuxDistro::Fedora;
    }
    if family.contains("arch") || family.contains("manjaro") || family.contains("endeavour") {
        return LinuxDistro::Arch;
    }
    if family.contains("alpine") {
        return LinuxDistro::Alpine;
    }
    if family.contains("suse") || family.contains("sles") {
        return LinuxDistro::OpenSuse;
    }
    LinuxDistro::Other
}

fn detect_terminal_name(term_program: &str) -> String {
    if !term_program.is_empty() {
        return term_program.to_string();
    }
    // WSL/MSYS/cygwin leave signatures in common env vars.
    for key in [
        "WT_SESSION",
        "ALACRITTY_LOG",
        "KITTY_WINDOW_ID",
        "WEZTERM_EXECUTABLE",
    ] {
        if env::var_os(key).is_some() {
            return match key {
                "WT_SESSION" => "Windows Terminal".to_string(),
                "ALACRITTY_LOG" => "Alacritty".to_string(),
                "KITTY_WINDOW_ID" => "kitty".to_string(),
                "WEZTERM_EXECUTABLE" => "WezTerm".to_string(),
                _ => key.to_string(),
            };
        }
    }
    if env::var("COLORTERM").is_ok() {
        "Color terminal".to_string()
    } else {
        "unknown".to_string()
    }
}

fn detect_shell(os: &Os) -> ShellKind {
    // $SHELL is authoritative on Unix. On Windows the heuristics are weaker —
    // we look at $0 and ComSpec, but ultimately let the user override in the
    // wizard if we got it wrong.
    #[cfg(unix)]
    {
        if let Ok(shell) = env::var("SHELL") {
            let lower = shell.to_lowercase();
            return parse_shell(&lower);
        }
    }
    let _ = os;
    #[cfg(windows)]
    {
        if env::var_os("MSYSTEM").is_some() {
            // MSYS2 / Git Bash.
            return ShellKind::Bash;
        }
        if let Ok(p) = env::var("PSModulePath") {
            if p.to_lowercase().contains("powershell")
                || p.to_lowercase().contains("WindowsPowerShell")
            {
                if which::which(ShellKind::PowerShell.executable_name()).is_ok() {
                    return ShellKind::PowerShell;
                }
                return ShellKind::WindowsPowerShell;
            }
        }
        if which::which(ShellKind::PowerShell.executable_name()).is_ok() {
            ShellKind::PowerShell
        } else {
            ShellKind::WindowsPowerShell
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        ShellKind::Unknown
    }
}

#[cfg(unix)]
fn parse_shell(path: &str) -> ShellKind {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    match name {
        s if s.contains("zsh") => ShellKind::Zsh,
        s if s.contains("fish") => ShellKind::Fish,
        s if s.contains("bash") => ShellKind::Bash,
        s if s.contains("pwsh") => ShellKind::PowerShell,
        s if s.contains("powershell") => ShellKind::PowerShell,
        s if s.contains("nu") => ShellKind::Nushell,
        _ => ShellKind::Bash,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::ShellKind;

    #[test]
    fn powershell_7_profile_uses_powershell_documents_dir() {
        let home = Some(PathBuf::from("C:/Users/test"));
        let profile = ShellKind::PowerShell.config_path(&home).unwrap();

        assert_eq!(
            profile,
            PathBuf::from("C:/Users/test")
                .join("Documents")
                .join("PowerShell")
                .join("Microsoft.PowerShell_profile.ps1")
        );
    }

    #[test]
    fn windows_powershell_profile_uses_windows_powershell_documents_dir() {
        let home = Some(PathBuf::from("C:/Users/test"));
        let profile = ShellKind::WindowsPowerShell.config_path(&home).unwrap();

        assert_eq!(
            profile,
            PathBuf::from("C:/Users/test")
                .join("Documents")
                .join("WindowsPowerShell")
                .join("Microsoft.PowerShell_profile.ps1")
        );
    }

    // ── Task 11: detect.rs tests ──

    #[test]
    fn test_os_detection() {
        let os = detect_os();
        // On this compile target, verify the OS enum matches cfg!.
        #[cfg(target_os = "windows")]
        assert_eq!(os, Os::Windows);

        #[cfg(target_os = "macos")]
        assert_eq!(os, Os::Macos);

        #[cfg(target_os = "linux")]
        assert!(matches!(os, Os::Linux(_)));

        // If none of the known OSes, it must be Unknown.
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        assert_eq!(os, Os::Unknown);
    }

    #[test]
    fn test_shell_config_paths() {
        let home = Some(PathBuf::from("/home/user"));

        // Bash
        assert_eq!(
            ShellKind::Bash.config_path(&home).unwrap(),
            PathBuf::from("/home/user/.bashrc")
        );

        // Zsh
        assert_eq!(
            ShellKind::Zsh.config_path(&home).unwrap(),
            PathBuf::from("/home/user/.zshrc")
        );

        // Fish (XDG-style)
        assert_eq!(
            ShellKind::Fish.config_path(&home).unwrap(),
            PathBuf::from("/home/user/.config/fish/config.fish")
        );

        // Nushell
        assert_eq!(
            ShellKind::Nushell.config_path(&home).unwrap(),
            PathBuf::from("/home/user/.config/nushell/config.nu")
        );

        // Nonexistent home returns None
        assert_eq!(ShellKind::Bash.config_path(&None), None);
    }

    #[test]
    fn test_terminal_detection() {
        // When TERM_PROGRAM is non-empty, return it verbatim.
        assert_eq!(detect_terminal_name("iTerm2"), "iTerm2");
        assert_eq!(detect_terminal_name("Terminal"), "Terminal");
        assert_eq!(
            detect_terminal_name("vscode"),
            "vscode"
        );

        // ── Test env-var-based detection with save/restore ──
        // Save current env state.
        let wt_saved = env::var_os("WT_SESSION");
        let alacritty_saved = env::var_os("ALACRITTY_LOG");
        let kitty_saved = env::var_os("KITTY_WINDOW_ID");
        let wezterm_saved = env::var_os("WEZTERM_EXECUTABLE");
        let colorterm_saved = env::var_os("COLORTERM");

        // Clear all so we start from a known baseline.
        env::remove_var("WT_SESSION");
        env::remove_var("ALACRITTY_LOG");
        env::remove_var("KITTY_WINDOW_ID");
        env::remove_var("WEZTERM_EXECUTABLE");
        env::remove_var("COLORTERM");

        // Empty string + no env vars = "unknown".
        assert_eq!(detect_terminal_name(""), "unknown");

        // Windows Terminal
        env::set_var("WT_SESSION", "test-session");
        assert_eq!(detect_terminal_name(""), "Windows Terminal");
        env::remove_var("WT_SESSION");

        // Alacritty
        env::set_var("ALACRITTY_LOG", "/tmp/alacritty.log");
        assert_eq!(detect_terminal_name(""), "Alacritty");
        env::remove_var("ALACRITTY_LOG");

        // kitty
        env::set_var("KITTY_WINDOW_ID", "42");
        assert_eq!(detect_terminal_name(""), "kitty");
        env::remove_var("KITTY_WINDOW_ID");

        // WezTerm
        env::set_var("WEZTERM_EXECUTABLE", "/usr/bin/wezterm");
        assert_eq!(detect_terminal_name(""), "WezTerm");
        env::remove_var("WEZTERM_EXECUTABLE");

        // COLORTERM fallback (no other vars set)
        env::set_var("COLORTERM", "truecolor");
        assert_eq!(detect_terminal_name(""), "Color terminal");
        env::remove_var("COLORTERM");

        // Restore original env state.
        if let Some(v) = wt_saved {
            env::set_var("WT_SESSION", v);
        }
        if let Some(v) = alacritty_saved {
            env::set_var("ALACRITTY_LOG", v);
        }
        if let Some(v) = kitty_saved {
            env::set_var("KITTY_WINDOW_ID", v);
        }
        if let Some(v) = wezterm_saved {
            env::set_var("WEZTERM_EXECUTABLE", v);
        }
        if let Some(v) = colorterm_saved {
            env::set_var("COLORTERM", v);
        }
    }

    #[test]
    fn test_linux_distro_parsing() {
        // Debian / Ubuntu family
        let debian = "ID=debian\nVERSION_ID=\"12\"\n";
        assert_eq!(parse_os_release(debian), LinuxDistro::Debian);

        let ubuntu = "ID=ubuntu\nID_LIKE=debian\n";
        assert_eq!(parse_os_release(ubuntu), LinuxDistro::Debian);

        let mint = "ID=linuxmint\nID_LIKE=ubuntu\n";
        assert_eq!(parse_os_release(mint), LinuxDistro::Debian);

        // Fedora / RHEL family
        let fedora = "ID=fedora\n";
        assert_eq!(parse_os_release(fedora), LinuxDistro::Fedora);

        let centos = "ID=\"centos\"\nID_LIKE=\"rhel fedora\"\n";
        assert_eq!(parse_os_release(centos), LinuxDistro::Fedora);

        let rocky = "ID=\"rocky\"\nID_LIKE=\"rhel fedora\"\n";
        assert_eq!(parse_os_release(rocky), LinuxDistro::Fedora);

        let amazon = "ID=\"amzn\"\n";
        assert_eq!(parse_os_release(amazon), LinuxDistro::Fedora);

        // Arch family
        let arch = "ID=arch\n";
        assert_eq!(parse_os_release(arch), LinuxDistro::Arch);

        let manjaro = "ID=manjaro\n";
        assert_eq!(parse_os_release(manjaro), LinuxDistro::Arch);

        // Alpine
        let alpine = "ID=alpine\n";
        assert_eq!(parse_os_release(alpine), LinuxDistro::Alpine);

        // OpenSUSE
        let suse = "ID=\"opensuse-leap\"\nID_LIKE=\"suse\"\n";
        assert_eq!(parse_os_release(suse), LinuxDistro::OpenSuse);

        let sles = "ID=\"sles\"\n";
        assert_eq!(parse_os_release(sles), LinuxDistro::OpenSuse);

        // Other / unknown
        let slackware = "ID=slackware\n";
        assert_eq!(parse_os_release(slackware), LinuxDistro::Other);

        // Empty content
        let empty = "";
        assert_eq!(parse_os_release(empty), LinuxDistro::Other);

        // No ID field
        let no_id = "FOO=bar\nBAZ=qux\n";
        assert_eq!(parse_os_release(no_id), LinuxDistro::Other);
    }
}
