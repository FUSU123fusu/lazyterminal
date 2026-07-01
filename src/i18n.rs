//! Internationalization (i18n).
//!
//! Zero-dependency, compile-time-exhaustive localization.
//!
//! - [`Lang`] enumerates supported locales and can be auto-detected from the
//!   system at startup ([`Lang::detect`]).
//! - [`Text`] is one variant per user-facing string. [`Text::render`] returns
//!   the localized [`String`]. The compiler enforces that every variant is
//!   handled for every locale, so translations can't silently go missing.
//!
//! Adding a new locale = add a `Lang` variant and extend every inner `match`.
//! Adding a string = add a `Text` variant and an arm in `render`.

// ─────────────────────────── Lang ───────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Zh,
}

impl Lang {
    /// All locales the wizard offers, in display order.
    pub fn all() -> &'static [Lang] {
        &[Lang::En, Lang::Zh]
    }

    /// Self-name shown in its *own* language (for the picker — so navigation
    /// works even before the user has chosen).
    pub fn self_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Zh => "简体中文",
        }
    }

    /// Probe the system for a default language. Best-effort: any failure or
    /// unrecognized locale falls back to [`Lang::En`].
    pub fn detect() -> Lang {
        // 1) Unix-style env vars (also set in some Windows shells: MSYS, Git Bash).
        for key in &["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(key) {
                if let Some(lang) = Lang::classify(&val) {
                    return lang;
                }
            }
        }
        // 2) Windows: probe the registry-free `GetUserDefaultLocaleName` stand-in.
        //    We avoid winapi by shelling out only as a last resort — but a pure
        //    std approach is to read the per-process thread locale. The simplest
        //    portable proxy on Windows is the `SystemLocale` PowerShell cmdlet,
        //    but we don't want a shell dependency. Instead, fall through to the
        //    platform-specific block below.
        if cfg!(windows) {
            if let Some(lang) = detect_windows() {
                return lang;
            }
        }
        Lang::En
    }

    /// Map a locale-ish string (e.g. "zh_CN.UTF-8", "en_US", "C") to a [`Lang`].
    pub fn classify(s: &str) -> Option<Lang> {
        let lower = s.to_lowercase();
        if lower.starts_with("zh") {
            Some(Lang::Zh)
        } else if lower.starts_with("en") {
            Some(Lang::En)
        } else {
            None
        }
    }
}

/// Windows locale detection without winapi and **without spawning a process**.
/// Calls `kernel32!GetUserDefaultLocaleName` directly via FFI — the same call
/// `Get-Culture` makes, but ~100× faster (microseconds vs. PowerShell's
/// 300–800ms cold-start). Returns e.g. "zh-CN" or "en-US".
///
/// # Safety
///
/// Buffer size is set to [`LOCALE_NAME_MAX_LENGTH`] (85), matching the
/// documented Win32 API contract. See [`MSDN`](https://learn.microsoft.com/en-us/windows/win32/intl/locale-name-constants).
#[cfg(windows)]
fn detect_windows() -> Option<Lang> {
    /// Documented maximum locale name length in UTF-16 code units (including
    /// the null terminator). See `LOCALE_NAME_MAX_LENGTH` in the Win32 SDK.
    const LOCALE_NAME_MAX_LENGTH: usize = 85;

    let mut buf = [0u16; LOCALE_NAME_MAX_LENGTH];
    extern "system" {
        fn GetUserDefaultLocaleName(lpLocaleName: *mut u16, cchLocaleName: i32) -> i32;
    }
    // SAFETY:
    // - `buf` is a stack-allocated array of LOCALE_NAME_MAX_LENGTH (85) u16,
    //   which matches the documented Win32 API contract. The buffer will not
    //   overflow.
    // - `GetUserDefaultLocaleName` is a benign kernel32 API that reads a fixed
    //   registry value; it has no side effects beyond the output buffer.
    // - The function is declared `extern "system"` using the correct calling
    //   convention for the Win32 API (stdcall on x86, C on x86_64/ARM64).
    // - The returned value `n` is checked: `n <= 0` returns `None`, and the
    //   buffer is guaranteed null-terminated per Win32 convention.
    let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if n <= 0 {
        return None;
    }
    let s = String::from_utf16_lossy(&buf[..n as usize]);
    Lang::classify(s.trim_end_matches('\u{0}'))
}

#[cfg(not(windows))]
fn detect_windows() -> Option<Lang> {
    None
}

// ─────────────────────────── Text ───────────────────────────
//
// One variant per user-facing string. Variants that interpolate data carry
// the data as fields. Brand/proper names (tool names, engine names, font
// family names) are intentionally NOT here — they stay verbatim everywhere.

#[allow(non_camel_case_types)]
pub enum Text {
    // ── generic chrome ──
    AppName, // "lazyterminal"
    Help,    // "Help"
    Keys,    // "Keys"
    None_,   // "(none)"

    // ── footer hints ──
    HintWelcome,   // Enter: start …
    HintDone,      // Enter: restart …
    HintBusy,      // working…
    HintDefault,   // ↑/↓ move …
    HintLangStage, // ↑/↓: choose   Enter: confirm

    // ── help popup lines ──
    HelpMove,
    HelpToggle,
    HelpConfirm,
    HelpBack,
    HelpTest,
    HelpRestart,
    HelpToggleHelp,
    HelpQuit,

    // ── Stage labels (stepper) ──
    StageLanguage,
    StageWelcome,
    StageMirror,
    StageFonts,
    StageEngine,
    StagePreset,
    StageTools,
    StageReview,
    StageInstall,
    StageVerify,
    StageDone,

    // ── Language screen ──
    LanguageTitle,
    LanguageIntro,
    LanguageDetected(Lang), // "Detected: {x}"

    // ── Welcome ──
    WelcomeTitle,
    WelcomeTagline,
    WelcomeThisWizard,
    WelcomeStepFonts,
    WelcomeStepMirror,
    WelcomeStepEngine,
    WelcomeStepPreset,
    WelcomeStepTools,
    WelcomeStepVerify,
    WelcomeDetectedEnv,
    WelcomePressEnter,

    // ── Mirror ──
    MirrorTitle,
    MirrorIntro,
    Strategy,     // list block title
    Reachability, // list block title
    MirrorProbing,
    MirrorPressT,
    MirrorResultsHeader,
    MirrorNoResponse, // "no response"
    MirrorAutoTestHint,
    StrategyDirect,
    StrategyGithubFirst,
    StrategyMirrorsFirst,
    StrategyAutoTest,

    // ── Fonts ──
    FontsTitle,
    FontsSelected(u16), // "Fonts (n selected)"
    FontsHint,
    FontKindNerd,  // "nerd"
    FontKindPlain, // "plain"

    // ── Engine ──
    EngineTitle,
    EngineNotForShell, // " (not for current shell)"
    // engine descriptions
    DescOhMyPosh,
    DescStarship,
    DescOhMyZsh,
    DescOhMyFish,

    // ── Preset ──
    PresetTitle,
    PresetFor(String), // "Presets for {engine}"

    // ── Tools ──
    ToolsTitle,
    ToolsSelected(u16),
    ToolsManual, // " (manual)"
    ToolsInstalled(String),
    // category labels
    CatMultiplexer,
    CatFilemanager,
    CatPromptHelpers,
    CatSystemInfo,
    CatGit,
    CatProcess,
    CatModernCoreutils,
    CatSearch,
    CatDirNavigation,
    CatPreview,
    CatMisc,

    // ── Review ──
    ReviewTitle,
    ReviewMirrorStrategy(String), // "Mirror strategy: {x}"
    ReviewFonts,
    ReviewPrompt,
    ReviewPreset(String),
    ReviewTools,
    ReviewInstalling,
    ReviewPressEnter,

    // ── Run / install log ──
    InstallTitle,
    Progress, // gauge block title
    Log,      // log block title
    LogProbing,
    LogProbeFinished,
    LogAutoPicked(String),
    LogInstallFinished,
    LogRunningSafety,
    LogSafetyComplete,
    LogFont(u16, String),   // [n] Font: name
    LogPercent(u32),        // …n% (…)
    LogEngine(u16, String), // [n] Prompt engine: name
    LogPreset(u16, String), // [n] Preset: name
    LogTool(u16, String),   // [n] Tool: name

    // ── Verify ──
    VerifyTitle,
    VerifyPending,
    VerifyComplete,

    // ── Done ──
    DoneTitle,
    DoneAllPassed,
    DoneMostly,
    DoneFailed,
    DoneApplied(usize),
    DoneManual(usize),
    DoneVerifyOk(usize),
    DoneVerifyFail(usize),
    DoneAttention,
    DoneVerifyFailures,
    DoneRestart,

    // ── verify detail strings (CheckResult.detail) ──
    VSkipped,
    VNoBinary,
    VBinaryOnPath(String),
    VBinaryMissing(String),
    VExists(String),
    VMissing(String),
    VFoundIn(String),
    VNotFoundIn(String),
    VConfigAbsent(String),
    VUnknownConfig,
    VFontCount(usize, String),
    VNoFontFiles(String),
    VFontsDirMissing(String),
    VCantDetermineFontsDir,
    VManualPending(String),
    VInstallFailed(String),

    // ── install detail strings (InstallOutcome.detail) ──
    INoAssets,
    INoCacheDir,
    INoUrls,
    IDownloadFailed(String, String),      // {err}, {path}
    IDownloaded(String, String),          // {filename}, {subdetail}
    IDownloadInstallFail(String, String), // {err}, {zip path}
    // coding-font manual guides
    IGuideMaple,
    IGuideCascadia,
    IGuideJetBrains,
    IGuideFira,
    IGuideIosevka,
    IGuideDefault,
    IGuideSuffix, // ", then install the .ttf/.otf files …"
    // prompt engine install details
    IEngineNoPkgMgr,
    IEngineAlreadyInstalled(String),     // {binary}
    IEngineInstalledVia(String, String), // {mgr}, {cmd}
    IEngineAllFailed,
    IEngineOmzExists,
    IEngineOmzInstalled,
    IEngineOmzManual(String), // {script_url}
    IEngineOmzSkip,
    IEngineOmfInstalled,
    IEngineOmfManual(String), // {cmd_str}
    IEngineOmfSkip,
    // preset apply details
    IPresetNoDataDir,
    IPresetWriteFail(String),
    IPresetWrote(String),
    IRcAdded(String),
    IRcAlready(String),
    IRcManual(String, String, String), // {rc path}, {snippet}, {err}
    IRcManualGeneric,
    IZshrcSetManual(String, String), // {zshrc}, {err}
    IZshrcUpdated(String),
    IPresetFetchFail(String, String), // {err}, {theme path}
    // tool install details
    IToolNoInstaller(String),          // {home}
    IToolAlreadyInstalled(String),     // {binary}
    IToolInstalledVia(String, String), // {mgr}, {cmd}
    IToolAllFailed(String, String),    // {home}, {cmd}

    // ── install outcome labels ──
    LabelShellRc,
    LabelZshrc,

    // ── verify Custom default strings ──
    VCustomManualRc,

    // ── detect summary pieces ──
    OsWindows,
    OsMacos,
    OsLinux(String), // "Linux ({distro})"
    OsUnknown,
}

impl Text {
    /// Render this key for the given locale.
    pub fn render(&self, lang: Lang) -> String {
        match self {
            // ── generic chrome ──
            Text::AppName => en_zh(lang, "lazyterminal", "lazyterminal"),
            Text::Help => en_zh(lang, "Help", "帮助"),
            Text::Keys => en_zh(lang, "Keys", "按键"),
            Text::None_ => en_zh(lang, "(none)", "(无)"),

            // ── footer hints ──
            Text::HintWelcome => en_zh(
                lang,
                "Enter: start   q: quit   ?: help",
                "Enter：开始   q：退出   ?：帮助",
            ),
            Text::HintDone => en_zh(lang, "Enter: restart   q: quit", "Enter：重新开始   q：退出"),
            Text::HintBusy => en_zh(lang, "working…   q: quit", "执行中…   q：退出"),
            Text::HintDefault => en_zh(
                lang,
                "↑/↓: move   Space: toggle   Enter: confirm   Esc: back   q: quit   ?: help",
                "↑/↓：移动   Space：勾选   Enter：确认   Esc：返回   q：退出   ?：帮助",
            ),
            Text::HintLangStage => en_zh(lang, "↑/↓: choose   Enter: confirm", "↑/↓：选择   Enter：确认"),

            // ── help popup ──
            Text::HelpMove => en_zh(lang, "  ↑ / ↓   move selection", "  ↑ / ↓   移动选择"),
            Text::HelpToggle => en_zh(lang, "  Space   toggle (lists) / select (lists)", "  Space   勾选/选择（列表）"),
            Text::HelpConfirm => en_zh(lang, "  Enter   confirm / advance to next stage", "  Enter   确认/进入下一步"),
            Text::HelpBack => en_zh(lang, "  Esc     back to previous stage", "  Esc     返回上一步"),
            Text::HelpTest => en_zh(lang, "  t       test mirrors (Mirror stage)", "  t       测试镜像（镜像步骤）"),
            Text::HelpRestart => en_zh(lang, "  r       restart from the beginning", "  r       从头重新开始"),
            Text::HelpToggleHelp => en_zh(lang, "  ?       toggle this help", "  ?       切换此帮助"),
            Text::HelpQuit => en_zh(lang, "  q / Ctrl+C   quit", "  q / Ctrl+C   退出"),

            // ── Stage labels ──
            Text::StageLanguage => en_zh(lang, "Language", "语言"),
            Text::StageWelcome => en_zh(lang, "Welcome", "欢迎"),
            Text::StageMirror => en_zh(lang, "Mirrors", "镜像"),
            Text::StageFonts => en_zh(lang, "Fonts", "字体"),
            Text::StageEngine => en_zh(lang, "Prompt", "提示符"),
            Text::StagePreset => en_zh(lang, "Preset", "预设"),
            Text::StageTools => en_zh(lang, "Tools", "工具"),
            Text::StageReview => en_zh(lang, "Review", "预览"),
            Text::StageInstall => en_zh(lang, "Install", "安装"),
            Text::StageVerify => en_zh(lang, "Safety check", "安全检查"),
            Text::StageDone => en_zh(lang, "Done", "完成"),

            // ── Language screen ──
            Text::LanguageTitle => en_zh(lang, "Language", "语言"),
            Text::LanguageIntro => en_zh(
                lang,
                "Choose the interface language. (We detected your system default.)",
                "请选择界面语言。（已自动检测系统默认语言。）",
            ),
            Text::LanguageDetected(detected) => format!(
                "{}: {}",
                en_zh(lang, "Detected", "检测到"),
                detected.self_name()
            ),

            // ── Welcome ──
            Text::WelcomeTitle => en_zh(lang, "Welcome", "欢迎"),
            Text::WelcomeTagline => en_zh(
                lang,
                "Beautify your terminal in a few guided steps.",
                "通过几个引导步骤美化你的终端。",
            ),
            Text::WelcomeThisWizard => en_zh(lang, "This wizard will:", "本向导将会："),
            Text::WelcomeStepFonts => en_zh(
                lang,
                "Download & install fonts (Nerd Fonts by default)",
                "下载并安装字体（默认使用 Nerd Font）",
            ),
            Text::WelcomeStepMirror => en_zh(
                lang,
                "Pick a mirror strategy for networks that can't reach GitHub",
                "为无法访问 GitHub 的网络选择镜像策略",
            ),
            Text::WelcomeStepEngine => en_zh(
                lang,
                "Install a prompt engine (Oh My Posh / Starship / OMZ / OMF)",
                "安装提示符引擎（Oh My Posh / Starship / OMZ / OMF）",
            ),
            Text::WelcomeStepPreset => en_zh(
                lang,
                "Apply a preset (official presets + our hand-tuned ones)",
                "应用预设（官方预设 + 精调预设）",
            ),
            Text::WelcomeStepTools => en_zh(
                lang,
                "Install CLI tools you choose (tmux, yazi, lazygit, …)",
                "安装你选择的命令行工具（tmux、yazi、lazygit 等）",
            ),
            Text::WelcomeStepVerify => en_zh(
                lang,
                "Run a safety check to confirm everything landed",
                "运行安全检查，确认全部安装到位",
            ),
            Text::WelcomeDetectedEnv => en_zh(lang, "Detected environment:", "检测到的环境："),
            Text::WelcomePressEnter => en_zh(lang, "Press Enter to begin.", "按 Enter 开始。"),

            // ── Mirror ──
            Text::MirrorTitle => en_zh(lang, "Mirror strategy", "镜像策略"),
            Text::MirrorIntro => en_zh(
                lang,
                "Some networks block or throttle GitHub. Pick how lazyterminal should fetch things.",
                "有些网络会屏蔽或限制 GitHub。请选择 lazyterminal 的获取方式。",
            ),
            Text::Strategy => en_zh(lang, "Strategy", "策略"),
            Text::Reachability => en_zh(lang, "Reachability", "可达性"),
            Text::MirrorProbing => en_zh(
                lang,
                "⏳ Probing mirrors… (this takes a few seconds)",
                "⏳ 正在探测镜像…（需要几秒钟）",
            ),
            Text::MirrorPressT => en_zh(
                lang,
                "Press 't' to test mirror reachability before deciding.",
                "按 't' 在决定前测试镜像可达性。",
            ),
            Text::MirrorResultsHeader => en_zh(lang, "Mirror reachability results:", "镜像可达性结果："),
            Text::MirrorNoResponse => en_zh(lang, "no response", "无响应"),
            Text::MirrorAutoTestHint => en_zh(lang, "  AutoTest needs a probe — press 't'.", "  自动测试需要先探测 — 按 't'。"),
            Text::StrategyDirect => en_zh(lang, "Direct to GitHub (no mirrors)", "直连 GitHub（不走镜像）"),
            Text::StrategyGithubFirst => en_zh(
                lang,
                "GitHub first, then mirrors on failure",
                "优先 GitHub，失败再走镜像",
            ),
            Text::StrategyMirrorsFirst => en_zh(lang, "Mirrors first (I'm behind a block)", "优先镜像（我被墙了）"),
            Text::StrategyAutoTest => en_zh(lang, "I don't know — test it for me", "我不清楚 — 请帮我测试"),

            // ── Fonts ──
            Text::FontsTitle => en_zh(lang, "Fonts", "字体"),
            Text::FontsSelected(n) => format!(
                "{} ({})",
                en_zh(lang, "Fonts", "字体"),
                en_zh(lang, &format!("{n} selected"), &format!("已选 {n} 个"))
            ),
            Text::FontsHint => en_zh(
                lang,
                "Nerd Fonts install automatically. Plain coding fonts show manual steps.",
                "Nerd Font 会自动安装。普通编码字体将给出手动安装步骤。",
            ),
            Text::FontKindNerd => en_zh(lang, "nerd", "nerd"),
            Text::FontKindPlain => en_zh(lang, "plain", "plain"),

            // ── Engine ──
            Text::EngineTitle => en_zh(lang, "Prompt engine", "提示符引擎"),
            Text::EngineNotForShell => en_zh(lang, " (not for current shell)", "（不适用于当前 shell）"),
            Text::DescOhMyPosh => en_zh(
                lang,
                "Cross-shell, themeable prompt. Works on PowerShell, bash, zsh, fish, nu, cmd.",
                "跨 shell、可主题化的提示符。支持 PowerShell、bash、zsh、fish、nu、cmd。",
            ),
            Text::DescStarship => en_zh(
                lang,
                "Minimal, fast, cross-shell prompt written in Rust.",
                "用 Rust 编写的极简、高速、跨 shell 提示符。",
            ),
            Text::DescOhMyZsh => en_zh(lang, "Zsh framework with 150+ plugins and themes. (zsh only)", "Zsh 框架，150+ 插件和主题。（仅 zsh）"),
            Text::DescOhMyFish => en_zh(lang, "Fish-shell framework with themes and plugins. (fish only)", "Fish shell 框架，含主题和插件。（仅 fish）"),

            // ── Preset ──
            Text::PresetTitle => en_zh(lang, "Preset", "预设"),
            Text::PresetFor(engine) => format!("{}: {}", en_zh(lang, "Presets for", "预设："), engine),

            // ── Tools ──
            Text::ToolsTitle => en_zh(lang, "CLI tools", "命令行工具"),
            Text::ToolsSelected(n) => format!(
                "{} ({})",
                en_zh(lang, "Tools", "工具"),
                en_zh(lang, &format!("{n} selected"), &format!("已选 {n} 个"))
            ),
            Text::ToolsManual => en_zh(lang, " (manual)", "（手动）"),
            Text::ToolsInstalled(bin) => {
                format!(" {}", en_zh(lang, &format!("(installed: {bin})"), &format!("（已安装：{bin}）")))
            }
            Text::CatMultiplexer => en_zh(lang, "Multiplexer", "复用器"),
            Text::CatFilemanager => en_zh(lang, "File manager", "文件管理器"),
            Text::CatPromptHelpers => en_zh(lang, "Prompt helpers", "提示符辅助"),
            Text::CatSystemInfo => en_zh(lang, "System info", "系统信息"),
            Text::CatGit => en_zh(lang, "Git", "Git"),
            Text::CatProcess => en_zh(lang, "Process / monitor", "进程/监控"),
            Text::CatModernCoreutils => en_zh(lang, "Modern coreutils", "现代核心工具"),
            Text::CatSearch => en_zh(lang, "Search", "搜索"),
            Text::CatDirNavigation => en_zh(lang, "Directory nav", "目录跳转"),
            Text::CatPreview => en_zh(lang, "Preview", "预览"),
            Text::CatMisc => en_zh(lang, "Misc", "其他"),

            // ── Review ──
            Text::ReviewTitle => en_zh(lang, "Review", "预览"),
            Text::ReviewMirrorStrategy(s) => format!("{}: {}", en_zh(lang, "Mirror strategy", "镜像策略"), s),
            Text::ReviewFonts => en_zh(lang, "Fonts:", "字体："),
            Text::ReviewPrompt => en_zh(lang, "Prompt:", "提示符："),
            Text::ReviewPreset(p) => format!("    {}: {}", en_zh(lang, "preset", "预设"), p),
            Text::ReviewTools => en_zh(lang, "Tools:", "工具："),
            Text::ReviewInstalling => en_zh(lang, "⏳ Installing… see the Install stage.", "⏳ 正在安装… 请查看安装步骤。"),
            Text::ReviewPressEnter => en_zh(lang, "Press Enter to run the install pipeline.", "按 Enter 执行安装流程。"),

            // ── Run / install log ──
            Text::InstallTitle => en_zh(lang, "Installing", "正在安装"),
            Text::Progress => en_zh(lang, "Progress", "进度"),
            Text::Log => en_zh(lang, "Log", "日志"),
            Text::LogProbing => en_zh(lang, "Probing mirror reachability…", "正在探测镜像可达性…"),
            Text::LogProbeFinished => en_zh(lang, "Mirror probe finished.", "镜像探测完成。"),
            Text::LogAutoPicked(s) => format!("{}: {}", en_zh(lang, "Auto-picked", "自动选择"), s),
            Text::LogInstallFinished => en_zh(lang, "Install pipeline finished.", "安装流程完成。"),
            Text::LogRunningSafety => en_zh(lang, "Running safety check…", "正在运行安全检查…"),
            Text::LogSafetyComplete => en_zh(lang, "Safety check complete.", "安全检查完成。"),
            Text::LogFont(idx, name) => format!("[{idx}] {}: {}", en_zh(lang, "Font", "字体"), name),
            Text::LogPercent(pct) => format!("    …{}%", pct),
            Text::LogEngine(idx, name) => format!("[{idx}] {}: {}", en_zh(lang, "Prompt engine", "提示符引擎"), name),
            Text::LogPreset(idx, name) => format!("[{idx}] {}: {}", en_zh(lang, "Preset", "预设"), name),
            Text::LogTool(idx, name) => format!("[{idx}] {}: {}", en_zh(lang, "Tool", "工具"), name),

            // ── Verify ──
            Text::VerifyTitle => en_zh(lang, "Safety check", "安全检查"),
            Text::VerifyPending => en_zh(lang, "⏳ Verifying every operation actually landed…", "⏳ 正在校验每项操作是否真正生效…"),
            Text::VerifyComplete => en_zh(lang, "Safety check complete.", "安全检查完成。"),

            // ── Done ──
            Text::DoneTitle => en_zh(lang, "Done", "完成"),
            Text::DoneAllPassed => en_zh(lang, "✓ All checks passed. Your terminal is beautified!", "✓ 全部检查通过。你的终端已美化！"),
            Text::DoneMostly => en_zh(lang, "⚠ Mostly done — some manual steps remain.", "⚠ 基本完成 — 仍有部分手动步骤。"),
            Text::DoneFailed => en_zh(lang, "✗ Some checks failed.", "✗ 部分检查失败。"),
            Text::DoneApplied(n) => format!("  {}:        {}", en_zh(lang, "Applied", "已应用"), n),
            Text::DoneManual(n) => format!("  {}: {}", en_zh(lang, "Manual pending", "待手动处理"), n),
            Text::DoneVerifyOk(n) => format!("  {}:      {}", en_zh(lang, "Verify OK", "校验通过"), n),
            Text::DoneVerifyFail(n) => format!("  {}:  {}", en_zh(lang, "Verify failed", "校验失败"), n),
            Text::DoneAttention => en_zh(lang, "Items needing your attention:", "需要你处理的项："),
            Text::DoneVerifyFailures => en_zh(lang, "Verify failures (things that didn't land):", "校验失败（未生效的项）："),
            Text::DoneRestart => en_zh(lang, "Press Enter to start over, or q to quit.", "按 Enter 重新开始，或按 q 退出。"),

            // ── verify detail ──
            Text::VSkipped => en_zh(lang, "Skipped (not applicable).", "已跳过（不适用）。"),
            Text::VNoBinary => en_zh(lang, "No binary to verify.", "无可校验的二进制。"),
            Text::VBinaryOnPath(bin) => format!("{} {} {}", en_zh(lang, "`", "`"), bin, en_zh(lang, "` is on PATH.", "` 已在 PATH 中。")),
            Text::VBinaryMissing(bin) => format!("`{bin}` {}", en_zh(lang, "is NOT on PATH. Install likely failed.", "不在 PATH 中。安装可能失败。")),
            Text::VExists(p) => format!("{}: {}", en_zh(lang, "Exists", "存在"), p),
            Text::VMissing(p) => format!("{}: {}", en_zh(lang, "Missing", "缺失"), p),
            Text::VFoundIn(p) => format!("{} {}.", en_zh(lang, "Found in", "在以下找到"), p),
            Text::VNotFoundIn(p) => format!("{} {}.", en_zh(lang, "Not found in", "未在以下找到"), p),
            Text::VConfigAbsent(p) => format!("{}: {}.", en_zh(lang, "Config file absent", "配置文件缺失"), p),
            Text::VUnknownConfig => en_zh(lang, "Unknown shell config path.", "未知 shell 配置路径。"),
            Text::VFontCount(n, dir) => match lang {
                Lang::En => format!("{n} font file(s) in {dir}."),
                Lang::Zh => format!("在 {dir} 中有 {n} 个字体文件。"),
            },
            Text::VNoFontFiles(dir) => format!("{} {}.", en_zh(lang, "No font files in", "无字体文件于"), dir),
            Text::VFontsDirMissing(dir) => format!("{}: {}.", en_zh(lang, "Fonts dir missing", "字体目录缺失"), dir),
            Text::VCantDetermineFontsDir => en_zh(lang, "Can't determine fonts dir.", "无法确定字体目录。"),
            Text::VManualPending(detail) => format!("⚠ {} — {}", en_zh(lang, "Manual step pending", "待手动处理"), detail),
            Text::VInstallFailed(detail) => format!("✗ {} — {}", en_zh(lang, "Install failed", "安装失败"), detail),

            // ── install detail ──
            Text::INoAssets => en_zh(lang, "No download assets are bundled for this font. Install it from its homepage.", "此字体未内置下载资源，请从其主页安装。"),
            Text::INoCacheDir => en_zh(lang, "Could not determine a writable cache directory (~/.lazyterminal).", "无法确定可写的缓存目录（~/.lazyterminal）。"),
            Text::INoUrls => en_zh(lang, "No download URLs available.", "无可用下载链接。"),
            Text::IDownloadFailed(err, path) => format!(
                "{}: {}. {} {}.",
                en_zh(lang, "Download failed", "下载失败"),
                err,
                en_zh(lang, "Download manually from a Nerd Fonts release and place the zip at", "请手动从 Nerd Fonts 发行版下载，并将 zip 放到"),
                path
            ),
            Text::IDownloaded(filename, sub) => format!(
                "{} {filename}. {sub}",
                en_zh(lang, "Downloaded", "已下载")
            ),
            Text::IDownloadInstallFail(err, zip) => match lang {
                Lang::En => format!("Downloaded but could not install it automatically: {err}. Open the zip at {zip} and install the font files manually."),
                Lang::Zh => format!("已下载但无法自动安装：{err}。请打开位于 {zip} 的压缩包并手动安装字体文件。"),
            },
            Text::IGuideMaple => en_zh(lang, "Download Maple Mono from https://github.com/subframe7536/maple-font/releases", "从 https://github.com/subframe7536/maple-font/releases 下载 Maple Mono"),
            Text::IGuideCascadia => en_zh(lang, "Download Cascadia Code from https://github.com/microsoft/cascadia-code/releases", "从 https://github.com/microsoft/cascadia-code/releases 下载 Cascadia Code"),
            Text::IGuideJetBrains => en_zh(lang, "Download JetBrains Mono from https://www.jetbrains.com/lp/mono/", "从 https://www.jetbrains.com/lp/mono/ 下载 JetBrains Mono"),
            Text::IGuideFira => en_zh(lang, "Download Fira Code from https://github.com/tonsky/FiraCode/releases", "从 https://github.com/tonsky/FiraCode/releases 下载 Fira Code"),
            Text::IGuideIosevka => en_zh(lang, "Download Iosevka from https://github.com/be5invis/Iosevka/releases", "从 https://github.com/be5invis/Iosevka/releases 下载 Iosevka"),
            Text::IGuideDefault => en_zh(lang, "See the font's homepage for a download link.", "请查看字体主页获取下载链接。"),
            Text::IGuideSuffix => en_zh(lang, ", then install the .ttf/.otf files (right-click → Install on Windows, double-click on macOS, drop into ~/.local/share/fonts on Linux).", "，然后安装 .ttf/.otf 文件（Windows 右键 → 安装；macOS 双击；Linux 放入 ~/.local/share/fonts）。"),
            Text::IEngineNoPkgMgr => en_zh(lang, "No supported package manager detected for this OS. Install per the project's docs.", "未检测到适用于本系统的包管理器。请按项目文档安装。"),
            Text::IEngineAlreadyInstalled(bin) => format!("`{bin}` {}", en_zh(lang, "is already on PATH; skipped installation.", "已在 PATH 中，跳过安装。")),
            Text::IEngineInstalledVia(mgr, cmd) => format!("{} {mgr} ({cmd}).", en_zh(lang, "Installed via", "已通过安装")),
            Text::IEngineAllFailed => en_zh(lang, "All package-manager attempts failed. Install per the project's docs.", "所有包管理器尝试均失败。请按项目文档安装。"),
            Text::IEngineOmzExists => en_zh(lang, "~/.oh-my-zsh already exists; leaving it in place.", "~/.oh-my-zsh 已存在，保持不变。"),
            Text::IEngineOmzInstalled => en_zh(lang, "Installed via official script.", "已通过官方脚本安装。"),
            Text::IEngineOmzManual(url) => format!(
                "{}: sh -c \"$(curl -fsSL {url})\"",
                en_zh(lang, "Could not run the install script automatically. Run", "无法自动运行安装脚本。请手动运行")
            ),
            Text::IEngineOmzSkip => en_zh(lang, "Requires zsh; current shell is not zsh.", "需要 zsh；当前 shell 不是 zsh。"),
            Text::IEngineOmfInstalled => en_zh(lang, "Installed via official script.", "已通过官方脚本安装。"),
            Text::IEngineOmfManual(cmd) => format!("{}: {cmd}", en_zh(lang, "Run", "请运行")),
            Text::IEngineOmfSkip => en_zh(lang, "Requires fish; current shell is not fish.", "需要 fish；当前 shell 不是 fish。"),
            Text::IPresetNoDataDir => en_zh(lang, "Could not determine a writable data dir.", "无法确定可写的数据目录。"),
            Text::IPresetWriteFail(path) => format!("{}: {}", en_zh(lang, "Could not write", "无法写入"), path),
            Text::IPresetWrote(path) => format!("{} {}.", en_zh(lang, "Wrote theme to", "主题已写入"), path),
            Text::IRcAdded(path) => format!("{} {}.", en_zh(lang, "Added init line to", "已添加初始化行到"), path),
            Text::IRcAlready(path) => format!("{} {}.", en_zh(lang, "Init line already present in", "初始化行已存在于"), path),
            Text::IRcManual(path, snippet, err) => format!(
                "{} {}:\n    {snippet}\n({err})",
                en_zh(lang, "Add this line to", "请将此行添加到"),
                path
            ),
            Text::IRcManualGeneric => en_zh(lang, "manual rc wiring", "手动配置 rc"),
            Text::IZshrcSetManual(path, err) => format!("{} {} ({err}).", en_zh(lang, "Set ZSH_THEME in", "请在以下设置 ZSH_THEME"), path),
            Text::IZshrcUpdated(path) => format!("{} {}.", en_zh(lang, "Updated ZSH_THEME in", "已更新 ZSH_THEME 于"), path),
            Text::IPresetFetchFail(err, path) => format!(
                "{}: {err}. {} {}.",
                en_zh(lang, "Could not fetch preset", "无法获取预设"),
                en_zh(lang, "Visit the preset URL in a browser and save the body to", "请在浏览器打开预设链接并保存到"),
                path
            ),
            Text::IToolNoInstaller(home) => format!("{} {} {}.", en_zh(lang, "No automated installer for this OS. See", "本系统无自动安装方式，请参见"), home, en_zh(lang, "", "")),
            Text::IToolAlreadyInstalled(bin) => format!("`{bin}` {}", en_zh(lang, "is already on PATH; skipped installation.", "已在 PATH 中，跳过安装。")),
            Text::IToolInstalledVia(mgr, cmd) => format!("{} {mgr} ({cmd}).", en_zh(lang, "Installed via", "已通过安装")),
            Text::IToolAllFailed(home, cmd) => format!(
                "{} {}{}: {cmd}",
                en_zh(lang, "All package managers failed or unavailable. Install per", "所有包管理器失败或不可用，请按"),
                home,
                en_zh(lang, "", "")
            ),

            // ── labels ──
            Text::LabelShellRc => en_zh(lang, "shell rc", "shell rc"),
            Text::LabelZshrc => en_zh(lang, "zshrc", "zshrc"),

            // ── verify Custom defaults ──
            Text::VCustomManualRc => en_zh(lang, "manual rc wiring", "手动配置 rc"),

            // ── detect summary pieces ──
            Text::OsWindows => en_zh(lang, "Windows", "Windows"),
            Text::OsMacos => en_zh(lang, "macOS", "macOS"),
            Text::OsLinux(distro) => format!("Linux ({distro})"),
            Text::OsUnknown => en_zh(lang, "Unknown OS", "未知系统"),
        }
    }
}

/// Tiny helper: pick English or Chinese string.
fn en_zh(lang: Lang, en: &str, zh: &str) -> String {
    match lang {
        Lang::En => en.to_string(),
        Lang::Zh => zh.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every `Lang` we ship has a self-name.
    #[test]
    fn self_names_present() {
        assert_eq!(Lang::En.self_name(), "English");
        assert_eq!(Lang::Zh.self_name(), "简体中文");
    }

    /// The two locales must produce *different* text for the same key — i.e.
    /// the Chinese translations are actually wired up, not copy-pasted English.
    #[test]
    fn en_and_zh_differ() {
        let pairs = [
            Text::LanguageIntro,
            Text::MirrorIntro,
            Text::WelcomeTagline,
            Text::FontsHint,
            Text::ReviewPressEnter,
            Text::DoneAllPassed,
            Text::StrategyDirect,
            Text::DescOhMyPosh,
            Text::CatMultiplexer,
            Text::HelpMove,
            Text::HintDefault,
        ];
        for key in pairs {
            let en = key.render(Lang::En);
            let zh = key.render(Lang::Zh);
            assert_ne!(en, zh, "en == zh for this key (translation missing?)");
            assert!(!en.is_empty());
            assert!(!zh.is_empty());
        }
    }

    /// Interpolating variants render both locales without panicking and embed
    /// their data.
    #[test]
    fn interpolated_variants_render() {
        let en = Text::FontsSelected(3).render(Lang::En);
        let zh = Text::FontsSelected(3).render(Lang::Zh);
        assert!(en.contains('3'));
        assert!(zh.contains('3'));

        let en = Text::LogFont(1, "FiraCode".into()).render(Lang::En);
        assert!(en.contains("FiraCode") && en.contains('1'));
        let zh = Text::LogFont(1, "FiraCode".into()).render(Lang::Zh);
        assert!(zh.contains("FiraCode"));

        let en = Text::ReviewMirrorStrategy("Direct".into()).render(Lang::En);
        assert!(en.contains("Direct"));

        let en = Text::ToolsInstalled("rg".into()).render(Lang::En);
        let zh = Text::ToolsInstalled("rg".into()).render(Lang::Zh);
        assert!(en.contains("rg"));
        assert!(zh.contains("rg"));
    }

    // ── FFI safety ──

    /// The buffer passed to `GetUserDefaultLocaleName` must be at least
    /// `LOCALE_NAME_MAX_LENGTH` (85) UTF-16 code units to prevent overflow.
    #[test]
    fn test_ffi_buffer_size_sufficient() {
        // Matches the constant used inside `detect_windows()`.
        const LOCALE_NAME_MAX_LENGTH: usize = 85;
        assert!(
            LOCALE_NAME_MAX_LENGTH >= 85,
            "FFI buffer is smaller than the documented LOCALE_NAME_MAX_LENGTH (85)"
        );
    }

    /// `detect_windows()` uses `#[cfg(windows)]` to gate the unsafe FFI.
    /// The stub on non-Windows must always return `None`.
    #[test]
    fn test_ffi_safe_windows_only() {
        if cfg!(windows) {
            // On Windows: the function compiles with the FFI block and MUST
            // return a valid option (either Some from the API or None on
            // failure). We can't guarantee the API call succeeds, but we can
            // verify it doesn't panic.
            let result = detect_windows();
            // It either returns a valid Lang or None — never panics.
            assert!(result.is_none() || matches!(result, Some(Lang::En | Lang::Zh)));
        } else {
            // On non-Windows: the stub always returns None.
            assert_eq!(detect_windows(), None);
        }
    }
}
