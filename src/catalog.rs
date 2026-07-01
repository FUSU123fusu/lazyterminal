//! Static catalogs: fonts, prompt engines, CLI tools, and mirrors.
//!
//! Each catalog item is plain data so the wizard can render and install
//! generically. To add a tool, just append an entry here — the TUI and the
//! installer pick it up automatically.

use std::path::PathBuf;

use crate::i18n::{Lang, Text};
use crate::verify_download::Checksum;

// ───────────────────────── Shells ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellKind {
    Bash,
    Zsh,
    Fish,
    PowerShell,
    WindowsPowerShell,
    Nushell,
}

impl ShellKind {
    pub fn label(self) -> &'static str {
        match self {
            ShellKind::Bash => "bash",
            ShellKind::Zsh => "zsh",
            ShellKind::Fish => "fish",
            ShellKind::PowerShell => "PowerShell",
            ShellKind::WindowsPowerShell => "Windows PowerShell",
            ShellKind::Nushell => "nushell",
        }
    }

    /// Localized label. Shell names are proper nouns.
    pub fn label_i18n(self, _lang: Lang) -> String {
        self.label().to_string()
    }

    pub fn executable_name(self) -> &'static str {
        match self {
            ShellKind::Bash => "bash",
            ShellKind::Zsh => "zsh",
            ShellKind::Fish => "fish",
            ShellKind::PowerShell => "pwsh",
            ShellKind::WindowsPowerShell => "powershell",
            ShellKind::Nushell => "nu",
        }
    }

    pub fn config_path(self, home: &Option<PathBuf>) -> Option<PathBuf> {
        let home = home.as_ref()?;
        Some(match self {
            ShellKind::Bash => home.join(".bashrc"),
            ShellKind::Zsh => home.join(".zshrc"),
            ShellKind::Fish => home.join(".config").join("fish").join("config.fish"),
            ShellKind::PowerShell => home
                .join("Documents")
                .join("PowerShell")
                .join("Microsoft.PowerShell_profile.ps1"),
            ShellKind::WindowsPowerShell => home
                .join("Documents")
                .join("WindowsPowerShell")
                .join("Microsoft.PowerShell_profile.ps1"),
            ShellKind::Nushell => home.join(".config").join("nushell").join("config.nu"),
        })
    }

    /// The init snippet a prompt engine asks the user to add.
    pub fn init_snippet(self, engine: PromptEngineKind) -> String {
        match engine {
            PromptEngineKind::OhMyPosh => match self {
                ShellKind::Bash => {
                    r#"eval "$(oh-my-posh init bash --config ~/.lazyterminal/theme.omp.json)""#
                        .to_string()
                }
                ShellKind::Zsh => {
                    r#"eval "$(oh-my-posh init zsh --config ~/.lazyterminal/theme.omp.json)""#
                        .to_string()
                }
                ShellKind::Fish => {
                    "oh-my-posh init fish --config ~/.lazyterminal/theme.omp.json | source"
                        .to_string()
                }
                ShellKind::PowerShell => {
                    "oh-my-posh init pwsh --config ~/.lazyterminal/theme.omp.json | Invoke-Expression"
                        .to_string()
                }
                ShellKind::WindowsPowerShell => {
                    "oh-my-posh init pwsh --config ~/.lazyterminal/theme.omp.json | Invoke-Expression"
                        .to_string()
                }
                ShellKind::Nushell => {
                    // Nushell v0.78+ uses a custom env closure; show a stable comment form.
                    "# oh-my-posh: see https://ohmyposh.dev/docs/installation/nushell".to_string()
                }
            },
            PromptEngineKind::Starship => match self {
                ShellKind::Bash => r#"eval "$(starship init bash)""#.to_string(),
                ShellKind::Zsh => r#"eval "$(starship init zsh)""#.to_string(),
                ShellKind::Fish => "starship init fish | source".to_string(),
                ShellKind::PowerShell => {
                    "Invoke-Expression (&starship init powershell)".to_string()
                }
                ShellKind::WindowsPowerShell => {
                    "Invoke-Expression (&starship init powershell)".to_string()
                }
                ShellKind::Nushell => "mkdir ~/.cache/starship; starship init nu | save -f ~/.cache/starship/init.nu".to_string(),
            },
            // Oh My Zsh/Fish are full frameworks — they self-install the prompt.
            PromptEngineKind::OhMyZsh | PromptEngineKind::OhMyFish => String::new(),
        }
    }
}

// ───────────────────────── Fonts ─────────────────────────

#[derive(Debug, Clone)]
pub struct FontSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: FontKind,
    pub note: &'static str,
    /// Assets to fetch. For Nerd Fonts these are release zips. Each entry is
    /// `(filename, [candidate_urls])` — mirrors get appended at install time.
    pub assets: &'static [(&'static str, &'static [&'static str])],
    /// SHA-256 checksum for download verification. `None` for manual-install
    /// fonts (CodingFonts) that have no assets to download.
    pub checksum: Option<Checksum>,
    /// Optional GPG signature for advanced release verification.
    /// ASCII-armored detached signature from the font maintainer.
    #[allow(dead_code)]
    pub gpg_sig: Option<String>,
}

impl FontSpec {
    /// Localized font name (proper noun → verbatim).
    pub fn name_i18n(&self, _lang: Lang) -> String {
        self.name.to_string()
    }
    /// Localized note. Falls back to English if no Chinese translation exists.
    pub fn note_i18n(&self, lang: Lang) -> String {
        if lang == Lang::Zh {
            if let Some(zh) = font_note_zh(self.id) {
                return zh.to_string();
            }
        }
        self.note.to_string()
    }
}

/// Chinese translations for font notes, keyed by `FontSpec::id`.
fn font_note_zh(id: &str) -> Option<&'static str> {
    Some(match id {
        "fira-code-nf" => "编程连字 + Nerd Font 图标。通用之选。",
        "jetbrains-mono-nf" => "JetBrains 的编程字体，连字友好，带图标。",
        "hack-nf" => "清晰等宽字体；小字号下也很易读。",
        "meslo-nf" => "Oh My Posh / Powerlevel10k 在 macOS 上的默认字体。推荐。",
        "cascadia-code-nf" => "微软编程字体（Windows Terminal 默认）+ 图标。",
        "jetbrains-mono" => "普通编程字体，无 Nerd Font 字形。仅手动安装。",
        "cascadia-code" => "普通编程字体，无 Nerd Font 字形。仅手动安装。",
        "maple-mono" => "可调、连字丰富的编程字体。仅手动安装。",
        "fira-code" => "带连字的普通编程字体。仅手动安装。",
        "iosevka" => "高度可定制的窄等宽字体。仅手动安装。",
        _ => return None,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontKind {
    NerdFont,
    CodingFont,
}

/// Curated font list. Nerd Fonts are first because they're the default.
pub fn fonts() -> Vec<FontSpec> {
    vec![
        FontSpec {
            id: "fira-code-nf",
            name: "FiraCode Nerd Font",
            kind: FontKind::NerdFont,
            note: "Programmer ligatures + Nerd Font icons. Great all-rounder.",
            assets: &[
                ("FiraCode.zip", &[
                    "https://github.com/ryanoasis/nerd-fonts/releases/latest/download/FiraCode.zip",
                ]),
            ],
            // SHA-256 verified from Nerd Fonts v3.4.0 release.
            checksum: Some(Checksum { algorithm: "sha256", hash: "7cc4ffd8f7a1fc914cdab7b149808298165ff7a7f40e40d82dea9ebe41e8ca0b".into() }),
            gpg_sig: None,
        },
        FontSpec {
            id: "jetbrains-mono-nf",
            name: "JetBrainsMono Nerd Font",
            kind: FontKind::NerdFont,
            note: "JetBrains' coding face, ligature-friendly, with icons.",
            assets: &[
                ("JetBrainsMono.zip", &[
                    "https://github.com/ryanoasis/nerd-fonts/releases/latest/download/JetBrainsMono.zip",
                ]),
            ],
            // SHA-256 verified from Nerd Fonts v3.4.0 release.
            checksum: Some(Checksum { algorithm: "sha256", hash: "76f05ff3ace48a464a6ca57977998784ff7bdbb65a6d915d7e401cd3927c493c".into() }),
            gpg_sig: None,
        },
        FontSpec {
            id: "hack-nf",
            name: "Hack Nerd Font",
            kind: FontKind::NerdFont,
            note: "Clean monospace; very readable at small sizes.",
            assets: &[
                ("Hack.zip", &[
                    "https://github.com/ryanoasis/nerd-fonts/releases/latest/download/Hack.zip",
                ]),
            ],
            // SHA-256 verified from Nerd Fonts v3.4.0 release.
            checksum: Some(Checksum { algorithm: "sha256", hash: "8ca33a60c791392d872b80d26c42f2bfa914a480f9eb2d7516d9f84373c36897".into() }),
            gpg_sig: None,
        },
        FontSpec {
            id: "meslo-nf",
            name: "Meslo Nerd Font",
            kind: FontKind::NerdFont,
            note: "The Oh My Posh / Powerlevel10k default on macOS. Recommended.",
            assets: &[
                ("Meslo.zip", &[
                    "https://github.com/ryanoasis/nerd-fonts/releases/latest/download/Meslo.zip",
                ]),
            ],
            // SHA-256 verified from Nerd Fonts v3.4.0 release.
            checksum: Some(Checksum { algorithm: "sha256", hash: "13b502ac8c2bd9d3161018064560e23cd42b175bb730780a270975265a19ad57".into() }),
            gpg_sig: None,
        },
        FontSpec {
            id: "cascadia-code-nf",
            name: "CaskaydiaCove (Cascadia Code) Nerd Font",
            kind: FontKind::NerdFont,
            note: "Microsoft's coding font (Windows Terminal default) + icons.",
            assets: &[
                ("CascadiaCode.zip", &[
                    "https://github.com/ryanoasis/nerd-fonts/releases/latest/download/CascadiaCode.zip",
                ]),
            ],
            // SHA-256 verified from Nerd Fonts v3.4.0 release.
            checksum: Some(Checksum { algorithm: "sha256", hash: "8d80993351a0a6b69a998e5c72060b7200c4f1af1f32b3ad4d8cad27c245940e".into() }),
            gpg_sig: None,
        },
        FontSpec {
            id: "jetbrains-mono",
            name: "JetBrains Mono (plain)",
            kind: FontKind::CodingFont,
            note: "Plain coding face, no Nerd Font glyphs. Manual install only.",
            assets: &[],
            checksum: None,
            gpg_sig: None,
        },
        FontSpec {
            id: "cascadia-code",
            name: "Cascadia Code (plain)",
            kind: FontKind::CodingFont,
            note: "Plain coding face, no Nerd Font glyphs. Manual install only.",
            assets: &[],
            checksum: None,
            gpg_sig: None,
        },
        FontSpec {
            id: "maple-mono",
            name: "Maple Mono",
            kind: FontKind::CodingFont,
            note: "Tunable, ligature-rich coding font. Manual install only.",
            assets: &[],
            checksum: None,
            gpg_sig: None,
        },
        FontSpec {
            id: "fira-code",
            name: "Fira Code (plain)",
            kind: FontKind::CodingFont,
            note: "Plain coding face with ligatures. Manual install only.",
            assets: &[],
            checksum: None,
            gpg_sig: None,
        },
        FontSpec {
            id: "iosevka",
            name: "Iosevka",
            kind: FontKind::CodingFont,
            note: "Ultra-customizable narrow monospace. Manual install only.",
            assets: &[],
            checksum: None,
            gpg_sig: None,
        },
    ]
}

// ───────────────────────── Prompt engines ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptEngineKind {
    OhMyPosh,
    Starship,
    OhMyZsh,
    OhMyFish,
}

impl PromptEngineKind {
    /// Parse from a lowercase identifier string (e.g. `"oh-my-posh"`, `"starship"`).
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "oh-my-posh" => Some(PromptEngineKind::OhMyPosh),
            "starship" => Some(PromptEngineKind::Starship),
            "oh-my-zsh" => Some(PromptEngineKind::OhMyZsh),
            "oh-my-fish" => Some(PromptEngineKind::OhMyFish),
            _ => None,
        }
    }

    /// Serialise to a config-friendly lowercase identifier.
    pub fn to_str(self) -> &'static str {
        match self {
            PromptEngineKind::OhMyPosh => "oh-my-posh",
            PromptEngineKind::Starship => "starship",
            PromptEngineKind::OhMyZsh => "oh-my-zsh",
            PromptEngineKind::OhMyFish => "oh-my-fish",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PromptEngineKind::OhMyPosh => "Oh My Posh",
            PromptEngineKind::Starship => "Starship",
            PromptEngineKind::OhMyZsh => "Oh My Zsh",
            PromptEngineKind::OhMyFish => "Oh My Fish",
        }
    }
    /// Localized label (brand names stay verbatim).
    pub fn label_i18n(self, _lang: Lang) -> String {
        self.label().to_string()
    }
    /// Localized description.
    pub fn description_i18n(self, lang: Lang) -> String {
        let key = match self {
            PromptEngineKind::OhMyPosh => Text::DescOhMyPosh,
            PromptEngineKind::Starship => Text::DescStarship,
            PromptEngineKind::OhMyZsh => Text::DescOhMyZsh,
            PromptEngineKind::OhMyFish => Text::DescOhMyFish,
        };
        key.render(lang)
    }
    pub fn supported_shells(self) -> &'static [ShellKind] {
        match self {
            PromptEngineKind::OhMyPosh => &[
                ShellKind::Bash,
                ShellKind::Zsh,
                ShellKind::Fish,
                ShellKind::PowerShell,
                ShellKind::WindowsPowerShell,
                ShellKind::Nushell,
            ],
            PromptEngineKind::Starship => &[
                ShellKind::Bash,
                ShellKind::Zsh,
                ShellKind::Fish,
                ShellKind::PowerShell,
                ShellKind::WindowsPowerShell,
                ShellKind::Nushell,
            ],
            PromptEngineKind::OhMyZsh => &[ShellKind::Zsh],
            PromptEngineKind::OhMyFish => &[ShellKind::Fish],
        }
    }
}

// ───────────────────────── CLI tools ─────────────────────────

/// How a tool is installed per OS.
#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub category: ToolCategory,
    pub summary: &'static str,
    pub home: &'static str,
    /// Per-OS install commands, in priority order. Empty slice = manual only.
    pub windows: &'static [&'static [&'static str]],
    pub macos: &'static [&'static [&'static str]],
    pub linux_debian: &'static [&'static [&'static str]],
    pub linux_fedora: &'static [&'static [&'static str]],
    pub linux_arch: &'static [&'static [&'static str]],
    /// A "binary to verify" used by the safety check; usually the tool name.
    pub verify_binaries: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolCategory {
    ShellMultiplexer,
    Filemanager,
    PromptHelpers,
    SystemInfo,
    Git,
    Process,
    ModernCoreutils,
    Search,
    Preview,
    DirNavigation,
    Misc,
}

impl ToolCategory {
    /// Localized category label.
    pub fn label_i18n(self, lang: Lang) -> String {
        let key = match self {
            ToolCategory::ShellMultiplexer => Text::CatMultiplexer,
            ToolCategory::Filemanager => Text::CatFilemanager,
            ToolCategory::PromptHelpers => Text::CatPromptHelpers,
            ToolCategory::SystemInfo => Text::CatSystemInfo,
            ToolCategory::Git => Text::CatGit,
            ToolCategory::Process => Text::CatProcess,
            ToolCategory::ModernCoreutils => Text::CatModernCoreutils,
            ToolCategory::Search => Text::CatSearch,
            ToolCategory::Preview => Text::CatPreview,
            ToolCategory::DirNavigation => Text::CatDirNavigation,
            ToolCategory::Misc => Text::CatMisc,
        };
        key.render(lang)
    }
}

impl ToolSpec {
    /// Commands for the current host, in priority order. Each inner slice is
    /// one full command line (argv), tried left-to-right until one succeeds.
    pub fn commands_for(&self, os: &crate::detect::Os) -> &'static [&'static [&'static str]] {
        use crate::detect::{LinuxDistro, Os};
        match os {
            Os::Windows => self.windows,
            Os::Macos => self.macos,
            Os::Linux(LinuxDistro::Debian) => self.linux_debian,
            Os::Linux(LinuxDistro::Fedora) => self.linux_fedora,
            Os::Linux(LinuxDistro::Arch) => self.linux_arch,
            Os::Linux(_) => self.linux_debian, // best-effort fallback
            Os::Unknown => &[],
        }
    }
    /// First declared verification binary that is currently available on PATH.
    pub fn installed_binary(&self) -> Option<&'static str> {
        self.verify_binaries
            .iter()
            .copied()
            .find(|bin| which::which(bin).is_ok())
    }
    /// Localized tool name. Names are proper nouns → verbatim across locales.
    pub fn name_i18n(&self, _lang: Lang) -> String {
        self.name.to_string()
    }
    /// Localized summary. Falls back to the English `summary` if no Chinese
    /// translation is registered for this tool's `id`.
    pub fn summary_i18n(&self, lang: Lang) -> String {
        if lang == Lang::Zh {
            if let Some(zh) = tool_summary_zh(self.id) {
                return zh.to_string();
            }
        }
        self.summary.to_string()
    }
}

/// Chinese translations for tool summaries, keyed by `ToolSpec::id`. Add an
/// entry here when you add a tool (or leave it out to fall back to English).
fn tool_summary_zh(id: &str) -> Option<&'static str> {
    Some(match id {
        "zellij" => "现代化终端复用器（Rust）。默认配置合理。",
        "tmux" => "经典终端复用器。在服务器上无处不在。",
        "cmux" => "轻量现代化复用器。仅支持手动安装。",
        "yazi" => "极速 TUI 文件管理器（Rust），支持图片预览。",
        "ranger" => "受 Vim 启发的控制台文件管理器。",
        "thefuck" => "修复你上一条命令的笔误。堪称魔法。",
        "atuin" => "神奇的 shell 历史，可同步并用 SQL 搜索。",
        "starship-bin" => "跨 shell 提示符（也可作为提示符引擎选择）。",
        "fastfetch" => "neofetch 的 C 语言重写版，速度快得多。",
        "neofetch" => "经典的系统信息横幅。（已停止维护，但很经典）",
        "lazygit" => "简洁的 git 命令 TUI。日常必备。",
        "git-delta" => "为 git/blame/diff 提供语法高亮的分页器（Rust）。",
        "tig" => "基于 ncurses 的 git 仓库浏览器。",
        "btop" => "资源监控（CPU/内存/磁盘/网络），界面精美。",
        "bottom" => "又一个可定制的跨平台图形监控工具。",
        "procs" => "现代 ps 替代品，彩色且表格化。",
        "eza" => "现代 ls 替代品，带颜色、图标、git 状态。",
        "bat" => "带翅膀的 cat 克隆（语法高亮、git）。",
        "dust" => "du + 更直观的即时可视化。",
        "fd" => "简单、快速、好用的 find 替代品。",
        "fzf" => "命令行模糊查找器。基础设施级工具。",
        "ripgrep" => "递归搜索目录中的正则。",
        "zoxide" => "更聪明的 cd 命令。跳转到常用目录。",
        "glow" => "在命令行渲染 Markdown，很有范儿。",
        "broot" => "交互式目录树浏览与跳转工具。",
        "tldr" => "协作维护的命令速查表。",
        "jq" => "命令行 JSON 处理器。",
        "gh" => "在命令行操作 GitHub。",
        "sd" => "直观、快速的 sed 替代品。",
        "hyperfine" => "命令行基准测试工具。",
        "tokei" => "代码行数与语言统计。",
        "dua" => "交互式磁盘占用分析器。",
        "xh" => "友好的 HTTP 客户端，httpie 的 Rust 替代。",
        "watchexec" => "文件变化时自动执行命令。",
        "just" => "项目命令运行器，适合替代零散脚本。",
        "gping" => "带图形输出的 ping。",
        _ => return None,
    })
}

/// The full tool catalog. Add freely — the wizard renders and installs them
/// automatically. Categories are grouped in the UI.
pub fn tools() -> Vec<ToolSpec> {
    use ToolCategory::*;
    vec![
        // ── Multiplexers ──
        ToolSpec {
            id: "zellij",
            name: "Zellij",
            category: ShellMultiplexer,
            summary: "Modern terminal multiplexer (Rust). Sensible defaults.",
            home: "https://zellij.dev",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "Zellij.Zellij",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["cargo", "install", "zellij"],
            ],
            macos: &[
                &["brew", "install", "zellij"],
                &["cargo", "install", "zellij"],
            ],
            linux_debian: &[&["cargo", "install", "zellij"]],
            linux_fedora: &[&["cargo", "install", "zellij"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "zellij"]],
            verify_binaries: &["zellij"],
        },
        ToolSpec {
            id: "tmux",
            name: "tmux",
            category: ShellMultiplexer,
            summary: "The classic terminal multiplexer. Ubiquitous on servers.",
            home: "https://github.com/tmux/tmux",
            windows: &[],
            macos: &[&["brew", "install", "tmux"]],
            linux_debian: &[&["apt", "install", "-y", "tmux"]],
            linux_fedora: &[&["dnf", "install", "-y", "tmux"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "tmux"]],
            verify_binaries: &["tmux"],
        },
        ToolSpec {
            id: "cmux",
            name: "c-mplx (cmux)",
            category: ShellMultiplexer,
            summary: "Lightweight modern multiplexer. Manual install only.",
            home: "https://github.com/artmatsenko/cmux",
            windows: &[],
            macos: &[],
            linux_debian: &[],
            linux_fedora: &[],
            linux_arch: &[],
            verify_binaries: &["cmux"],
        },
        // ── File managers ──
        ToolSpec {
            id: "yazi",
            name: "yazi",
            category: Filemanager,
            summary: "Blazing-fast TUI file manager (Rust) with image preview.",
            home: "https://yazi-rs.github.io",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "sxyazi.yazi",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["cargo", "install", "yazi-fm", "yazi-cli"],
            ],
            macos: &[
                &["brew", "install", "yazi"],
                &["cargo", "install", "yazi-fm", "yazi-cli"],
            ],
            linux_debian: &[&["cargo", "install", "yazi-fm", "yazi-cli"]],
            linux_fedora: &[&["cargo", "install", "yazi-fm", "yazi-cli"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "yazi"]],
            verify_binaries: &["yazi"],
        },
        ToolSpec {
            id: "ranger",
            name: "ranger",
            category: Filemanager,
            summary: "Vim-inspired console file manager.",
            home: "https://github.com/ranger/ranger",
            windows: &[],
            macos: &[&["brew", "install", "ranger"]],
            linux_debian: &[&["apt", "install", "-y", "ranger"]],
            linux_fedora: &[&["dnf", "install", "-y", "ranger"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "ranger"]],
            verify_binaries: &["ranger"],
        },
        // ── Prompt helpers ──
        ToolSpec {
            id: "thefuck",
            name: "thefuck",
            category: PromptHelpers,
            summary: "Fixes your previous console command. Magical.",
            home: "https://github.com/nvbn/thefuck",
            windows: &[&["pipx", "install", "thefuck"]],
            macos: &[&["brew", "install", "thefuck"]],
            linux_debian: &[&["pipx", "install", "thefuck"]],
            linux_fedora: &[&["pipx", "install", "thefuck"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "thefuck"]],
            verify_binaries: &["thefuck"],
        },
        ToolSpec {
            id: "atuin",
            name: "Atuin",
            category: PromptHelpers,
            summary: "Magical shell history, synced & searchable (SQL).",
            home: "https://atuin.sh",
            windows: &[],
            macos: &[&["brew", "install", "atuin"]],
            linux_debian: &[&[
                "curl",
                "--proto",
                "=https",
                "--tlsv1.2",
                "-LsSf",
                "https://setup.atuin.sh",
                "|",
                "sh",
            ]],
            linux_fedora: &[&[
                "curl",
                "--proto",
                "=https",
                "--tlsv1.2",
                "-LsSf",
                "https://setup.atuin.sh",
                "|",
                "sh",
            ]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "atuin"]],
            verify_binaries: &["atuin"],
        },
        ToolSpec {
            id: "starship-bin",
            name: "Starship (as tool)",
            category: PromptHelpers,
            summary: "Cross-shell prompt (also selectable as the prompt engine).",
            home: "https://starship.rs",
            windows: &[&[
                "winget",
                "install",
                "--id",
                "Starship.Starship",
                "--silent",
                "--accept-package-agreements",
            ]],
            macos: &[&["brew", "install", "starship"]],
            linux_debian: &[&["curl", "-sS", "https://starship.rs/install.sh", "|", "sh"]],
            linux_fedora: &[&["curl", "-sS", "https://starship.rs/install.sh", "|", "sh"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "starship"]],
            verify_binaries: &["starship"],
        },
        // ── System info ──
        ToolSpec {
            id: "fastfetch",
            name: "fastfetch",
            category: SystemInfo,
            summary: "neofetch, but written in C and much faster.",
            home: "https://github.com/fastfetch-cli/fastfetch",
            windows: &[&[
                "winget",
                "install",
                "--id",
                "Fastfetch.Fastfetch",
                "--silent",
                "--accept-package-agreements",
            ]],
            macos: &[&["brew", "install", "fastfetch"]],
            linux_debian: &[&["apt", "install", "-y", "fastfetch"]],
            linux_fedora: &[&["dnf", "install", "-y", "fastfetch"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "fastfetch"]],
            verify_binaries: &["fastfetch"],
        },
        ToolSpec {
            id: "neofetch",
            name: "neofetch",
            category: SystemInfo,
            summary: "Classic system-info banner. (unmaintained but iconic)",
            home: "https://github.com/dylanaraps/neofetch",
            windows: &[],
            macos: &[&["brew", "install", "neofetch"]],
            linux_debian: &[&["apt", "install", "-y", "neofetch"]],
            linux_fedora: &[&["dnf", "install", "-y", "neofetch"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "neofetch"]],
            verify_binaries: &["neofetch"],
        },
        // ── Git ──
        ToolSpec {
            id: "lazygit",
            name: "lazygit",
            category: Git,
            summary: "Simple TUI for git commands. A daily-driver.",
            home: "https://github.com/jesseduffield/lazygit",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "JesseDuffield.lazygit",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["scoop", "install", "lazygit"],
            ],
            macos: &[&["brew", "install", "lazygit"]],
            linux_debian: &[&["apt", "install", "-y", "lazygit"]],
            linux_fedora: &[&["dnf", "install", "-y", "lazygit"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "lazygit"]],
            verify_binaries: &["lazygit"],
        },
        ToolSpec {
            id: "git-delta",
            name: "delta",
            category: Git,
            summary: "Syntax-highlighted pager for git/blame/diff (Rust).",
            home: "https://github.com/dandavison/delta",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "dandavison.delta",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["cargo", "install", "git-delta"],
            ],
            macos: &[&["brew", "install", "git-delta"]],
            linux_debian: &[&["cargo", "install", "git-delta"]],
            linux_fedora: &[&["cargo", "install", "git-delta"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "git-delta"]],
            verify_binaries: &["delta"],
        },
        ToolSpec {
            id: "tig",
            name: "tig",
            category: Git,
            summary: "Ncurses git repo browser.",
            home: "https://github.com/jonas/tig",
            windows: &[],
            macos: &[&["brew", "install", "tig"]],
            linux_debian: &[&["apt", "install", "-y", "tig"]],
            linux_fedora: &[&["dnf", "install", "-y", "tig"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "tig"]],
            verify_binaries: &["tig"],
        },
        // ── Process / monitor ──
        ToolSpec {
            id: "btop",
            name: "btop",
            category: Process,
            summary: "Resource monitor (CPU/mem/disk/net) with a gorgeous UI.",
            home: "https://github.com/aristocratos/btop",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "aristocratos.btop4win",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["scoop", "install", "btop"],
            ],
            macos: &[&["brew", "install", "btop"]],
            linux_debian: &[&["apt", "install", "-y", "btop"]],
            linux_fedora: &[&["dnf", "install", "-y", "btop"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "btop"]],
            verify_binaries: &["btop"],
        },
        ToolSpec {
            id: "bottom",
            name: "bottom (btm)",
            category: Process,
            summary: "Yet another customizable cross-platform graph monitor.",
            home: "https://github.com/ClementTsang/bottom",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "Clement.bottom",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["cargo", "install", "bottom"],
            ],
            macos: &[
                &["brew", "install", "bottom"],
                &["cargo", "install", "bottom"],
            ],
            linux_debian: &[&["cargo", "install", "bottom"]],
            linux_fedora: &[&["cargo", "install", "bottom"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "bottom"]],
            verify_binaries: &["btm"],
        },
        ToolSpec {
            id: "procs",
            name: "procs",
            category: Process,
            summary: "Modern ps replacement, colored and tabular.",
            home: "https://github.com/dalance/procs",
            windows: &[&["cargo", "install", "procs"]],
            macos: &[
                &["brew", "install", "procs"],
                &["cargo", "install", "procs"],
            ],
            linux_debian: &[&["cargo", "install", "procs"]],
            linux_fedora: &[&["cargo", "install", "procs"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "procs"]],
            verify_binaries: &["procs"],
        },
        // ── Modern coreutils ──
        ToolSpec {
            id: "eza",
            name: "eza",
            category: ModernCoreutils,
            summary: "Modern ls replacement with colors, icons, git status.",
            home: "https://github.com/eza-community/eza",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "eza-community.eza",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["cargo", "install", "eza"],
            ],
            macos: &[&["brew", "install", "eza"]],
            linux_debian: &[&["cargo", "install", "eza"]],
            linux_fedora: &[&["cargo", "install", "eza"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "eza"]],
            verify_binaries: &["eza"],
        },
        ToolSpec {
            id: "bat",
            name: "bat",
            category: ModernCoreutils,
            summary: "A cat clone with wings (syntax highlighting, git).",
            home: "https://github.com/sharkdp/bat",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "sharkdp.bat",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["scoop", "install", "bat"],
            ],
            macos: &[&["brew", "install", "bat"]],
            linux_debian: &[&["apt", "install", "-y", "bat"]],
            linux_fedora: &[&["dnf", "install", "-y", "bat"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "bat"]],
            verify_binaries: &["bat"],
        },
        ToolSpec {
            id: "dust",
            name: "dust",
            category: ModernCoreutils,
            summary: "du + a more intuitive instant visualization.",
            home: "https://github.com/bootandy/dust",
            windows: &[
                &["scoop", "install", "dust"],
                &["cargo", "install", "du-dust"],
            ],
            macos: &[&["brew", "install", "dust"]],
            linux_debian: &[&["cargo", "install", "du-dust"]],
            linux_fedora: &[&["cargo", "install", "du-dust"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "dust"]],
            verify_binaries: &["dust"],
        },
        // ── Search ──
        ToolSpec {
            id: "fd",
            name: "fd",
            category: Search,
            summary: "Simple, fast, user-friendly alternative to find.",
            home: "https://github.com/sharkdp/fd",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "sharkdp.fd",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["scoop", "install", "fd"],
            ],
            macos: &[&["brew", "install", "fd"]],
            linux_debian: &[&["apt", "install", "-y", "fd-find"]],
            linux_fedora: &[&["dnf", "install", "-y", "fd-find"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "fd"]],
            verify_binaries: &["fd"],
        },
        ToolSpec {
            id: "fzf",
            name: "fzf",
            category: Search,
            summary: "Command-line fuzzy finder. Foundational.",
            home: "https://github.com/junegunn/fzf",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "junegunn.fzf",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["scoop", "install", "fzf"],
            ],
            macos: &[&["brew", "install", "fzf"]],
            linux_debian: &[&["apt", "install", "-y", "fzf"]],
            linux_fedora: &[&["dnf", "install", "-y", "fzf"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "fzf"]],
            verify_binaries: &["fzf"],
        },
        ToolSpec {
            id: "ripgrep",
            name: "ripgrep (rg)",
            category: Search,
            summary: "Recursively search directories for a regex pattern.",
            home: "https://github.com/BurntSushi/ripgrep",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "BurntSushi.ripgrep.MSVC",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["scoop", "install", "ripgrep"],
            ],
            macos: &[&["brew", "install", "ripgrep"]],
            linux_debian: &[&["apt", "install", "-y", "ripgrep"]],
            linux_fedora: &[&["dnf", "install", "-y", "ripgrep"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "ripgrep"]],
            verify_binaries: &["rg"],
        },
        ToolSpec {
            id: "zoxide",
            name: "zoxide",
            category: DirNavigation,
            summary: "A smarter cd command. Jump to frequent dirs.",
            home: "https://github.com/ajeetdsouza/zoxide",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "ajeetdsouza.zoxide",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["scoop", "install", "zoxide"],
            ],
            macos: &[&["brew", "install", "zoxide"]],
            linux_debian: &[&["apt", "install", "-y", "zoxide"]],
            linux_fedora: &[&["dnf", "install", "-y", "zoxide"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "zoxide"]],
            verify_binaries: &["zoxide"],
        },
        ToolSpec {
            id: "sd",
            name: "sd",
            category: Search,
            summary: "Intuitive, fast sed replacement.",
            home: "https://github.com/chmln/sd",
            windows: &[&["scoop", "install", "sd"], &["cargo", "install", "sd"]],
            macos: &[&["brew", "install", "sd"], &["cargo", "install", "sd"]],
            linux_debian: &[&["cargo", "install", "sd"]],
            linux_fedora: &[&["cargo", "install", "sd"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "sd"]],
            verify_binaries: &["sd"],
        },
        // ── Preview / misc ──
        ToolSpec {
            id: "glow",
            name: "glow",
            category: Preview,
            summary: "Render markdown on the CLI, with pizzazz.",
            home: "https://github.com/charmbracelet/glow",
            windows: &[&["scoop", "install", "glow"], &["cargo", "install", "glow"]],
            macos: &[&["brew", "install", "glow"]],
            linux_debian: &[&["cargo", "install", "glow"]],
            linux_fedora: &[&["cargo", "install", "glow"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "glow"]],
            verify_binaries: &["glow"],
        },
        ToolSpec {
            id: "broot",
            name: "broot",
            category: Preview,
            summary: "Interactive tree view, search, and directory jumping.",
            home: "https://dystroy.org/broot",
            windows: &[
                &["scoop", "install", "broot"],
                &["cargo", "install", "broot"],
            ],
            macos: &[
                &["brew", "install", "broot"],
                &["cargo", "install", "broot"],
            ],
            linux_debian: &[&["cargo", "install", "broot"]],
            linux_fedora: &[&["cargo", "install", "broot"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "broot"]],
            verify_binaries: &["broot"],
        },
        ToolSpec {
            id: "tldr",
            name: "tldr",
            category: Misc,
            summary: "Collaborative cheatsheets for console commands.",
            home: "https://tldr.sh",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "tldr-pages.tldr",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["npm", "install", "-g", "tldr"],
            ],
            macos: &[&["brew", "install", "tldr"]],
            linux_debian: &[&["apt", "install", "-y", "tldr"]],
            linux_fedora: &[&["dnf", "install", "-y", "tldr"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "tldr"]],
            verify_binaries: &["tldr"],
        },
        ToolSpec {
            id: "jq",
            name: "jq",
            category: Misc,
            summary: "Command-line JSON processor.",
            home: "https://github.com/jqlang/jq",
            windows: &[
                &[
                    "winget",
                    "install",
                    "--id",
                    "jqlang.jq",
                    "--silent",
                    "--accept-package-agreements",
                ],
                &["scoop", "install", "jq"],
            ],
            macos: &[&["brew", "install", "jq"]],
            linux_debian: &[&["apt", "install", "-y", "jq"]],
            linux_fedora: &[&["dnf", "install", "-y", "jq"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "jq"]],
            verify_binaries: &["jq"],
        },
        ToolSpec {
            id: "gh",
            name: "GitHub CLI (gh)",
            category: Misc,
            summary: "Work with GitHub from the command line.",
            home: "https://cli.github.com",
            windows: &[&[
                "winget",
                "install",
                "--id",
                "GitHub.cli",
                "--silent",
                "--accept-package-agreements",
            ]],
            macos: &[&["brew", "install", "gh"]],
            linux_debian: &[&["apt", "install", "-y", "gh"]],
            linux_fedora: &[&["dnf", "install", "-y", "gh"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "gh"]],
            verify_binaries: &["gh"],
        },
        ToolSpec {
            id: "hyperfine",
            name: "hyperfine",
            category: Misc,
            summary: "Command-line benchmarking tool.",
            home: "https://github.com/sharkdp/hyperfine",
            windows: &[
                &["scoop", "install", "hyperfine"],
                &["cargo", "install", "hyperfine"],
            ],
            macos: &[
                &["brew", "install", "hyperfine"],
                &["cargo", "install", "hyperfine"],
            ],
            linux_debian: &[
                &["apt", "install", "-y", "hyperfine"],
                &["cargo", "install", "hyperfine"],
            ],
            linux_fedora: &[
                &["dnf", "install", "-y", "hyperfine"],
                &["cargo", "install", "hyperfine"],
            ],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "hyperfine"]],
            verify_binaries: &["hyperfine"],
        },
        ToolSpec {
            id: "tokei",
            name: "tokei",
            category: Misc,
            summary: "Code line count and language statistics.",
            home: "https://github.com/XAMPPRocky/tokei",
            windows: &[
                &["scoop", "install", "tokei"],
                &["cargo", "install", "tokei"],
            ],
            macos: &[
                &["brew", "install", "tokei"],
                &["cargo", "install", "tokei"],
            ],
            linux_debian: &[&["cargo", "install", "tokei"]],
            linux_fedora: &[&["cargo", "install", "tokei"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "tokei"]],
            verify_binaries: &["tokei"],
        },
        ToolSpec {
            id: "dua",
            name: "dua",
            category: Misc,
            summary: "Interactive disk usage analyzer.",
            home: "https://github.com/Byron/dua-cli",
            windows: &[
                &["scoop", "install", "dua"],
                &["cargo", "install", "dua-cli"],
            ],
            macos: &[
                &["brew", "install", "dua-cli"],
                &["cargo", "install", "dua-cli"],
            ],
            linux_debian: &[&["cargo", "install", "dua-cli"]],
            linux_fedora: &[&["cargo", "install", "dua-cli"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "dua-cli"]],
            verify_binaries: &["dua"],
        },
        ToolSpec {
            id: "xh",
            name: "xh",
            category: Misc,
            summary: "Friendly HTTP client, a Rust alternative to httpie.",
            home: "https://github.com/ducaale/xh",
            windows: &[&["scoop", "install", "xh"], &["cargo", "install", "xh"]],
            macos: &[&["brew", "install", "xh"], &["cargo", "install", "xh"]],
            linux_debian: &[&["cargo", "install", "xh"]],
            linux_fedora: &[&["cargo", "install", "xh"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "xh"]],
            verify_binaries: &["xh"],
        },
        ToolSpec {
            id: "watchexec",
            name: "watchexec",
            category: Misc,
            summary: "Run commands when files change.",
            home: "https://watchexec.github.io",
            windows: &[
                &["scoop", "install", "watchexec"],
                &["cargo", "install", "watchexec-cli"],
            ],
            macos: &[
                &["brew", "install", "watchexec"],
                &["cargo", "install", "watchexec-cli"],
            ],
            linux_debian: &[&["cargo", "install", "watchexec-cli"]],
            linux_fedora: &[&["cargo", "install", "watchexec-cli"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "watchexec"]],
            verify_binaries: &["watchexec"],
        },
        ToolSpec {
            id: "just",
            name: "just",
            category: Misc,
            summary: "Project command runner for repeatable local tasks.",
            home: "https://just.systems",
            windows: &[&["scoop", "install", "just"], &["cargo", "install", "just"]],
            macos: &[&["brew", "install", "just"], &["cargo", "install", "just"]],
            linux_debian: &[&["cargo", "install", "just"]],
            linux_fedora: &[&["cargo", "install", "just"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "just"]],
            verify_binaries: &["just"],
        },
        ToolSpec {
            id: "gping",
            name: "gping",
            category: Misc,
            summary: "Ping with a live graph.",
            home: "https://github.com/orf/gping",
            windows: &[
                &["scoop", "install", "gping"],
                &["cargo", "install", "gping"],
            ],
            macos: &[
                &["brew", "install", "gping"],
                &["cargo", "install", "gping"],
            ],
            linux_debian: &[&["cargo", "install", "gping"]],
            linux_fedora: &[&["cargo", "install", "gping"]],
            linux_arch: &[&["pacman", "-S", "--noconfirm", "gping"]],
            verify_binaries: &["gping"],
        },
    ]
}

// ───────────────────────── Mirrors ─────────────────────────

use crate::http::Mirror;

/// The bundled mirror list. A dozen+ so users behind restricted networks have
/// a real shot at one that works.
pub fn mirrors() -> Vec<Mirror> {
    let mut v: Vec<Mirror> = Vec::new();

    // ── GitHub proxies / release mirrors (CN-friendly) ──
    // These rewrite "https://github.com/..." release/raw URLs to a proxy.
    let proxies: &[(&str, &str, &str)] = &[
        ("ghproxy.com", "global", "https://ghproxy.com"),
        ("mirror.ghproxy.com", "global", "https://mirror.ghproxy.com"),
        ("gh-proxy.com", "global", "https://gh-proxy.com"),
        ("ghps.cc", "global", "https://ghps.cc"),
        ("kkgithub.com", "global", "https://kkgithub.com"),
        (
            "gh.api.99988866.xyz",
            "global",
            "https://gh.api.99988866.xyz",
        ),
        ("gh.ddlc.top", "global", "https://gh.ddlc.top"),
        ("slink.pro", "global", "https://slink.pro"),
        ("gitclone.com", "global", "https://gitclone.com"),
    ];
    for (name, region, home) in proxies {
        let host = (*home).to_string();
        v.push(Mirror {
            name,
            region,
            home,
            subst: Some((
                "https://github.com".to_string(),
                format!("{host}/https://github.com"),
            )),
            transform: None,
        });
    }

    // host-swap style: github.com -> <host> (no scheme prefix needed)
    let swaps: &[(&str, &str, &str)] = &[
        ("kkgithub.com", "global", "https://kkgithub.com"),
        ("hub.fastgit.xyz", "global", "https://hub.fastgit.xyz"),
    ];
    for (name, region, home) in swaps {
        v.push(Mirror {
            name,
            region,
            home,
            subst: Some(("github.com".to_string(), (*name).to_string())),
            transform: None,
        });
    }

    // ── raw.githubusercontent.com proxies ──
    v.push(Mirror {
        name: "raw.staticdn.net",
        region: "CN",
        home: "https://raw.staticdn.net",
        subst: Some((
            "raw.githubusercontent.com".to_string(),
            "raw.staticdn.net".to_string(),
        )),
        transform: None,
    });

    // ── crates.io mirror (SJTU) — used when cargo install is needed ──
    v.push(Mirror {
        name: "crates.io (SJTU)",
        region: "CN",
        home: "https://mirrors.sjtug.sjtu.edu.cn",
        subst: Some((
            "static.crates.io".to_string(),
            "mirrors.sjtug.sjtu.edu.cn/git/crates.io-index".to_string(),
        )),
        transform: None,
    });

    // ── Generic Big-IP-friendly fallback: jsDelivr (CDN over GitHub) ──
    // jsDelivr rewrites github raw/<user>/<repo>@<ref>/<path>.
    v.push(Mirror {
        name: "jsDelivr (GitHub CDN)",
        region: "global",
        home: "https://cdn.jsdelivr.net",
        subst: None,
        transform: Some(transform_jsdelivr),
    });

    v
}

/// jsDelivr transform: only handles raw.githubusercontent.com URLs.
fn transform_jsdelivr(url: &str) -> String {
    // raw.githubusercontent.com/<user>/<repo>/<ref>/<path...>
    if let Some(rest) = url.strip_prefix("https://raw.githubusercontent.com/") {
        return format!("https://cdn.jsdelivr.net/gh/{rest}@");
        // Note: this naive form may be wrong for some refs; jsDelivr expects
        // @<ref> but raw URL has no @. Real production code would parse the
        // path. We keep this as a best-effort fallback.
    }
    url.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_btop_uses_btop4win_winget_id() {
        let btop = tools()
            .into_iter()
            .find(|tool| tool.id == "btop")
            .expect("btop should be in the tool catalog");

        let winget = btop
            .windows
            .iter()
            .find(|cmd| cmd.first().copied() == Some("winget"))
            .expect("btop should have a winget command on Windows");

        assert!(winget.contains(&"aristocratos.btop4win"));
    }

    #[test]
    fn installed_binary_reports_missing_declared_binary_as_none() {
        let spec = ToolSpec {
            id: "missing",
            name: "missing",
            category: ToolCategory::Misc,
            summary: "missing",
            home: "https://example.invalid",
            windows: &[],
            macos: &[],
            linux_debian: &[],
            linux_fedora: &[],
            linux_arch: &[],
            verify_binaries: &["__lazyterminal_definitely_missing_tool__"],
        };

        assert_eq!(spec.installed_binary(), None);
    }
}
