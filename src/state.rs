//! Wizard state machine.
//!
//! The [`App`] holds all selection + progress state and bridges to a
//! background worker thread via channels. The TUI reads from `App` and
//! forwards input via [`tui::handle_input`].

use std::collections::{HashMap, HashSet};
use std::sync::mpsc;

use crate::catalog::{self, FontSpec, PromptEngineKind, ToolSpec};
use crate::config;
use crate::config::UserConfig;
use crate::detect::Environment;
use crate::http::Mirror;
use crate::http::ProbeResult;
use crate::i18n::{Lang, Text};
use crate::install::{self, InstallOutcome, Status};
use crate::presets::{self, Preset};
use crate::verify::CheckResult;

/// Top-level wizard stages, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    Language,
    Welcome,
    Mirror,
    Fonts,
    Engine,
    Preset,
    Tools,
    Review,
    Run,
    Verify,
    Done,
}

impl Stage {
    pub fn all() -> &'static [Stage] {
        &[
            Stage::Language,
            Stage::Welcome,
            Stage::Mirror,
            Stage::Fonts,
            Stage::Engine,
            Stage::Preset,
            Stage::Tools,
            Stage::Review,
            Stage::Run,
            Stage::Verify,
            Stage::Done,
        ]
    }
    pub fn label(self, lang: Lang) -> String {
        let key = match self {
            Stage::Language => Text::StageLanguage,
            Stage::Welcome => Text::StageWelcome,
            Stage::Mirror => Text::StageMirror,
            Stage::Fonts => Text::StageFonts,
            Stage::Engine => Text::StageEngine,
            Stage::Preset => Text::StagePreset,
            Stage::Tools => Text::StageTools,
            Stage::Review => Text::StageReview,
            Stage::Run => Text::StageInstall,
            Stage::Verify => Text::StageVerify,
            Stage::Done => Text::StageDone,
        };
        key.render(lang)
    }
    pub fn prev(self) -> Option<Stage> {
        let all = Stage::all();
        let i = all.iter().position(|&s| s == self)?;
        i.checked_sub(1).and_then(|prev| all.get(prev)).copied()
    }
}

/// Mirror strategy chosen by the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MirrorStrategy {
    /// Go direct to GitHub, ignore mirrors.
    DirectOnly,
    /// Try GitHub first; if a download fails, fall back to mirrors.
    GithubThenMirrors,
    /// Probe mirrors first and prefer the fastest reachable one.
    MirrorsFirst,
    /// User asked us to test reachability and decide.
    AutoTest,
}

impl MirrorStrategy {
    /// Parse from a config string (e.g. `"direct"`, `"mirror-first"`, `"test-it"`).
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "direct" => Some(MirrorStrategy::DirectOnly),
            "github-first" => Some(MirrorStrategy::GithubThenMirrors),
            "mirror-first" => Some(MirrorStrategy::MirrorsFirst),
            "test-it" => Some(MirrorStrategy::AutoTest),
            _ => None,
        }
    }

    /// Serialise to a config string.
    pub fn to_str(self) -> &'static str {
        match self {
            MirrorStrategy::DirectOnly => "direct",
            MirrorStrategy::GithubThenMirrors => "github-first",
            MirrorStrategy::MirrorsFirst => "mirror-first",
            MirrorStrategy::AutoTest => "test-it",
        }
    }

    pub fn label(self, lang: Lang) -> String {
        let key = match self {
            MirrorStrategy::DirectOnly => Text::StrategyDirect,
            MirrorStrategy::GithubThenMirrors => Text::StrategyGithubFirst,
            MirrorStrategy::MirrorsFirst => Text::StrategyMirrorsFirst,
            MirrorStrategy::AutoTest => Text::StrategyAutoTest,
        };
        key.render(lang)
    }
    pub fn all() -> &'static [MirrorStrategy] {
        &[
            MirrorStrategy::DirectOnly,
            MirrorStrategy::GithubThenMirrors,
            MirrorStrategy::MirrorsFirst,
            MirrorStrategy::AutoTest,
        ]
    }
}

/// Outcomes the TUI may signal back to the main loop.
pub enum AppEvent {
    Quit,
    Restart,
}

/// Messages the background worker sends to the main thread.
enum WorkerMsg {
    ProbeDone(Vec<ProbeResult>),
    InstallDone(Vec<InstallOutcome>),
    VerifyDone(Vec<CheckResult>),
    Log(String),
}

/// What the worker is currently doing (shown in the Run/Verify UI).
#[derive(Debug, Clone, Default)]
pub struct Progress {
    pub total: usize,
    pub log: Vec<String>,
    /// Number of completed install items (incremented when a new LogFont/LogEngine/LogPreset/LogTool appears).
    pub done_count: usize,
}

impl Progress {
    pub fn push_log(&mut self, line: impl Into<String>) {
        let l = line.into();
        self.log.push(l);
        // Cap log to last 500 lines to bound memory.
        if self.log.len() > 500 {
            let drop = self.log.len() - 500;
            self.log.drain(..drop);
        }
    }
}

const WORKER_DISCONNECTED_LABEL: &str = "background worker";

fn worker_disconnected_detail(lang: Lang) -> String {
    match lang {
        Lang::En => "Background worker stopped before reporting a result.".to_string(),
        Lang::Zh => "后台任务在返回结果前已停止。".to_string(),
    }
}

/// The full wizard state. Owned by the main thread; mutated via input + worker.
pub struct App {
    pub env: Environment,
    pub stage: Stage,
    pub show_help: bool,
    pub lang: Lang,
    /// System-detected language, computed once at startup (cached so the UI
    /// never re-runs the locale probe, which spawns a process on Windows).
    pub detected_lang: Lang,

    // ── CLI overrides ──
    pub dry_run: bool,
    pub no_color: bool,
    pub skip_mirror_probe: bool,

    // ── selections ──
    pub mirror_strategy: MirrorStrategy,
    pub selected_font_ids: HashSet<String>,
    pub engine: Option<PromptEngineKind>,
    pub preset_id: Option<String>,
    pub selected_tool_ids: HashSet<String>,

    // ── catalogs (cloned for convenience) ──
    pub fonts: Vec<FontSpec>,
    pub tools: Vec<ToolSpec>,
    /// Cached `installed_binary()` results — computed once to avoid spawning
    /// `which::which()` on every frame (hundreds of process spawns/sec on Windows).
    pub installed_tools: HashMap<String, Option<&'static str>>,
    pub mirrors: Vec<Mirror>,

    // ── background worker plumbing ──
    pub probe_results: Vec<ProbeResult>,
    pub probe_running: bool,
    pub install_outcomes: Vec<InstallOutcome>,
    pub verify_results: Vec<CheckResult>,
    pub progress: Progress,
    pub busy: bool,
    pub error: Option<String>,
    worker_rx: Option<mpsc::Receiver<WorkerMsg>>,
}

impl App {
    pub fn new(env: Environment) -> Self {
        let detected = Lang::detect();
        let mut app = App {
            env,
            stage: Stage::Language,
            show_help: false,
            lang: detected,
            detected_lang: detected,
            dry_run: false,
            no_color: false,
            skip_mirror_probe: false,
            mirror_strategy: MirrorStrategy::GithubThenMirrors,
            selected_font_ids: HashSet::new(),
            engine: None,
            preset_id: None,
            selected_tool_ids: HashSet::new(),
            fonts: catalog::fonts(),
            tools: catalog::tools(),
            installed_tools: HashMap::new(),
            mirrors: catalog::mirrors(),
            probe_results: Vec::new(),
            probe_running: false,
            install_outcomes: Vec::new(),
            verify_results: Vec::new(),
            progress: Progress::default(),
            busy: false,
            error: None,
            worker_rx: None,
        };
        // Restore saved preferences from disk, silently ignoring errors.
        if let Ok(cfg) = config::load() {
            app.apply_config(cfg);
        }
        app.refresh_installed_tools();
        app
    }

    pub fn reset_to(&mut self, stage: Stage) {
        self.stage = stage;
        self.error = None;
    }

    pub fn go_to(&mut self, stage: Stage) {
        self.stage = stage;
    }

    /// Apply a loaded [`UserConfig`] to restore saved preferences.
    pub fn apply_config(&mut self, cfg: UserConfig) {
        if let Some(ref lang_str) = cfg.lang {
            if let Some(l) = Lang::classify(lang_str) {
                self.lang = l;
            }
        }
        if let Some(ref strategy) = cfg.mirror_strategy {
            if let Some(s) = MirrorStrategy::from_str(strategy) {
                self.mirror_strategy = s;
            }
        }
        if !cfg.selected_fonts.is_empty() {
            self.selected_font_ids = cfg.selected_fonts.into_iter().collect();
        }
        if let Some(ref engine_str) = cfg.last_engine {
            if let Some(e) = PromptEngineKind::from_str(engine_str) {
                self.engine = Some(e);
            }
        }
        if let Some(ref preset) = cfg.last_preset {
            self.preset_id = Some(preset.clone());
        }
        if !cfg.selected_tools.is_empty() {
            self.selected_tool_ids = cfg.selected_tools.into_iter().collect();
        }
    }

    /// Persist current selections to `~/.lazyterminal/config.toml`.
    pub fn save_config(&self) {
        let mut fonts: Vec<String> = self.selected_font_ids.iter().cloned().collect();
        fonts.sort();
        let mut tools: Vec<String> = self.selected_tool_ids.iter().cloned().collect();
        tools.sort();
        let cfg = UserConfig {
            lang: match self.lang {
                Lang::En => Some("en".to_string()),
                Lang::Zh => Some("zh-CN".to_string()),
            },
            mirror_strategy: Some(self.mirror_strategy.to_str().to_string()),
            selected_fonts: fonts,
            last_engine: self.engine.map(|e| e.to_str().to_string()),
            last_preset: self.preset_id.clone(),
            selected_tools: tools,
        };
        let _ = config::save(&cfg);
    }

    /// Cache installed-binary lookups for every tool in the catalog.
    /// Called once at startup and again when entering the Tools stage so the
    /// hot draw path never spawns `which::which()` processes.
    pub fn refresh_installed_tools(&mut self) {
        self.installed_tools.clear();
        for tool in &self.tools {
            self.installed_tools
                .insert(tool.id.to_string(), tool.installed_binary());
        }
    }

    // ── selection helpers ──

    pub fn toggle_font(&mut self, id: &str) {
        if self.selected_font_ids.contains(id) {
            self.selected_font_ids.remove(id);
        } else {
            self.selected_font_ids.insert(id.to_string());
        }
    }

    pub fn toggle_tool(&mut self, id: &str) {
        if self.selected_tool_ids.contains(id) {
            self.selected_tool_ids.remove(id);
        } else {
            self.selected_tool_ids.insert(id.to_string());
        }
    }

    pub fn presets_for_engine(&self) -> Vec<Preset> {
        self.engine.map(presets::presets_for).unwrap_or_default()
    }

    pub fn selected_fonts(&self) -> Vec<&FontSpec> {
        self.fonts
            .iter()
            .filter(|f| self.selected_font_ids.contains(f.id))
            .collect()
    }
    pub fn selected_tools(&self) -> Vec<&ToolSpec> {
        self.tools
            .iter()
            .filter(|t| self.selected_tool_ids.contains(t.id))
            .collect()
    }
    pub fn selected_preset(&self) -> Option<Preset> {
        let id = self.preset_id.as_ref()?;
        self.presets_for_engine().into_iter().find(|p| p.id == id)
    }

    /// Mirrors to actually route downloads through, given the strategy.
    pub fn active_mirrors(&self) -> Vec<Mirror> {
        match self.mirror_strategy {
            MirrorStrategy::DirectOnly => vec![],
            _ => self.mirrors.clone(),
        }
    }

    pub fn prefer_mirrors(&self) -> bool {
        matches!(self.mirror_strategy, MirrorStrategy::MirrorsFirst)
    }

    // ── background actions ──

    /// Kick off the mirror reachability probe (for AutoTest or for the
    /// "test" action on the Mirror screen).
    pub fn start_probe(&mut self) {
        if self.probe_running || self.busy {
            return;
        }
        self.probe_running = true;
        self.busy = true;
        self.progress.push_log(Text::LogProbing.render(self.lang));

        let (tx, rx) = mpsc::channel::<WorkerMsg>();
        self.worker_rx = Some(rx);
        let mirrors = self.mirrors.clone();
        std::thread::spawn(move || {
            // Probe GitHub first, then each mirror against a small release URL.
            let canonical = "https://github.com/ryanoasis/nerd-fonts/releases/latest";
            let mut results = vec![crate::http::probe(canonical)];
            for m in &mirrors {
                let url = crate::http::through_mirror(m, canonical);
                let mut r = crate::http::probe(&url);
                r.url = m.name.to_string();
                results.push(r);
            }
            let _ = tx.send(WorkerMsg::ProbeDone(results));
        });
    }

    /// Kick off the full install pipeline. Spawns a worker that installs fonts,
    /// the prompt engine, the preset, and each selected tool, streaming log
    /// lines back.
    pub fn start_install(&mut self) {
        if self.busy {
            return;
        }
        if self.dry_run {
            return;
        }
        self.busy = true;
        self.error = None;
        self.install_outcomes.clear();
        self.progress = Progress::default();

        let (tx, rx) = mpsc::channel::<WorkerMsg>();
        self.worker_rx = Some(rx);

        // Snapshot everything the worker needs (it must be 'static + Send).
        let env = self.env.clone();
        let lang = self.lang;
        let mirrors = self.active_mirrors();
        let prefer_mirrors = self.prefer_mirrors();
        let fonts: Vec<FontSpec> = self.selected_fonts().into_iter().cloned().collect();
        let tools: Vec<ToolSpec> = self.selected_tools().into_iter().cloned().collect();
        let engine = self.engine;
        let preset = self.selected_preset();

        // Count items for progress.
        let mut total = fonts.len();
        if engine.is_some() {
            total += 1;
        }
        if preset.is_some() {
            total += 1;
        }
        total += tools.len();
        self.progress.total = total;

        std::thread::spawn(move || {
            let tx = tx;
            let mut idx = 0usize;
            let mut outcomes: Vec<InstallOutcome> = Vec::new();

            // Fonts
            for f in &fonts {
                idx += 1;
                let _ = tx.send(WorkerMsg::Log(
                    Text::LogFont(idx as u16, f.name_i18n(lang)).render(lang),
                ));
                let outcome = install::install_font(
                    f,
                    &env,
                    &mirrors,
                    prefer_mirrors,
                    lang,
                    &mut |read, total| {
                        if let Some(t) = total {
                            if t > 0 {
                                let pct = read.saturating_mul(100).checked_div(t).unwrap_or(0);
                                let _ = tx.send(WorkerMsg::Log(
                                    Text::LogPercent(pct as u32).render(lang),
                                ));
                            }
                        }
                    },
                );
                outcomes.push(outcome);
            }

            // Prompt engine
            if let Some(eng) = engine {
                idx += 1;
                let _ = tx.send(WorkerMsg::Log(
                    Text::LogEngine(idx as u16, eng.label_i18n(lang)).render(lang),
                ));
                let mut o =
                    install::install_prompt_engine(eng, &env, &mirrors, prefer_mirrors, lang);
                outcomes.append(&mut o);
            }

            // Preset
            if let Some(p) = preset {
                idx += 1;
                let _ = tx.send(WorkerMsg::Log(
                    Text::LogPreset(idx as u16, p.name_i18n(lang)).render(lang),
                ));
                let mut o = install::apply_preset(&p, &env, &mirrors, prefer_mirrors, lang);
                outcomes.append(&mut o);
            }

            // Tools
            for t in &tools {
                idx += 1;
                let _ = tx.send(WorkerMsg::Log(
                    Text::LogTool(idx as u16, t.name_i18n(lang)).render(lang),
                ));
                let outcome = install::install_tool(t, &env, prefer_mirrors, lang);
                outcomes.push(outcome);
            }

            let _ = tx.send(WorkerMsg::InstallDone(outcomes));
        });
    }

    /// Kick off the final safety check over collected outcomes.
    pub fn start_verify(&mut self) {
        if self.busy {
            return;
        }
        self.busy = true;
        let (tx, rx) = mpsc::channel::<WorkerMsg>();
        self.worker_rx = Some(rx);
        let env = self.env.clone();
        let lang = self.lang;
        let outcomes = self.install_outcomes.clone();
        std::thread::spawn(move || {
            let results = crate::verify::verify_all(&outcomes, &env, lang);
            let _ = tx.send(WorkerMsg::VerifyDone(results));
        });
    }

    /// Drain the worker channel (non-blocking) and apply any arrived messages.
    /// Called every loop iteration from the main thread.
    pub fn poll_worker(&mut self) {
        // Collect into a local Vec so the immutable borrow of self.worker_rx
        // ends before we mutate self via apply_worker_msg.
        let mut drained: Vec<WorkerMsg> = Vec::new();
        let mut disconnected = false;
        loop {
            let next = match &self.worker_rx {
                Some(rx) => rx.try_recv(),
                None => return,
            };
            match next {
                Ok(msg) => drained.push(msg),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
        for msg in drained {
            self.apply_worker_msg(msg);
        }
        if disconnected {
            if self.stage == Stage::Verify && self.verify_results.is_empty() {
                self.verify_results.push(CheckResult {
                    label: WORKER_DISCONNECTED_LABEL.to_string(),
                    ok: false,
                    detail: worker_disconnected_detail(self.lang),
                });
                self.stage = Stage::Done;
            }
            self.busy = false;
            self.probe_running = false;
            self.worker_rx = None;
        }
    }

    fn apply_worker_msg(&mut self, msg: WorkerMsg) {
        match msg {
            WorkerMsg::ProbeDone(results) => {
                self.probe_results = results;
                self.probe_running = false;
                self.busy = false;
                self.progress
                    .push_log(Text::LogProbeFinished.render(self.lang));

                // If AutoTest, auto-pick a strategy based on results.
                if self.mirror_strategy == MirrorStrategy::AutoTest {
                    let github_ok = self
                        .probe_results
                        .first()
                        .map(|r| r.reachable)
                        .unwrap_or(false);
                    let any_mirror_ok = self.probe_results.iter().skip(1).any(|r| r.reachable);
                    self.mirror_strategy = if github_ok {
                        MirrorStrategy::GithubThenMirrors
                    } else if any_mirror_ok {
                        MirrorStrategy::MirrorsFirst
                    } else {
                        MirrorStrategy::GithubThenMirrors
                    };
                    self.progress.push_log(
                        Text::LogAutoPicked(self.mirror_strategy.label(self.lang))
                            .render(self.lang),
                    );
                }
                self.worker_rx = None;
            }
            WorkerMsg::Log(line) => {
                // Track done_count when a new item log line appears (e.g. "[1] Font: ...").
                if line.starts_with('[') {
                    self.progress.done_count += 1;
                }
                self.progress.push_log(line);
            }
            WorkerMsg::InstallDone(outcomes) => {
                self.install_outcomes = outcomes;
                self.busy = false;
                self.progress
                    .push_log(Text::LogInstallFinished.render(self.lang));
                self.progress
                    .push_log(Text::LogRunningSafety.render(self.lang));
                self.stage = Stage::Verify;
                self.worker_rx = None;
                // Immediately launch the verify pass.
                self.start_verify();
            }
            WorkerMsg::VerifyDone(results) => {
                self.verify_results = results;
                self.busy = false;
                self.progress
                    .push_log(Text::LogSafetyComplete.render(self.lang));
                self.stage = Stage::Done;
                self.worker_rx = None;
            }
        }
    }

    /// Count of manual/failed items after install — used for the Done summary.
    pub fn manual_count(&self) -> usize {
        self.install_outcomes
            .iter()
            .filter(|o| o.status == Status::ManualRequired || o.status == Status::Failed)
            .count()
    }
    pub fn applied_count(&self) -> usize {
        self.install_outcomes
            .iter()
            .filter(|o| o.status == Status::Applied || o.status == Status::AppliedWithCaveat)
            .count()
    }
    pub fn verify_pass(&self) -> usize {
        self.verify_results.iter().filter(|r| r.ok).count()
    }
    pub fn verify_fail(&self) -> usize {
        self.verify_results.iter().filter(|r| !r.ok).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::ShellKind;
    use crate::detect::Os;

    fn env() -> Environment {
        Environment {
            os: Os::Windows,
            arch: "x86_64".to_string(),
            terminal: "test".to_string(),
            shell: ShellKind::PowerShell,
            shell_config_path: None,
            home: None,
        }
    }

    #[test]
    fn verify_worker_disconnect_finishes_with_visible_failure() {
        let (tx, rx) = mpsc::channel::<WorkerMsg>();
        drop(tx);

        let mut app = App::new(env());
        app.lang = Lang::En;
        app.stage = Stage::Verify;
        app.busy = true;
        app.worker_rx = Some(rx);

        app.poll_worker();

        assert_eq!(app.stage, Stage::Done);
        assert!(!app.busy);
        assert_eq!(app.verify_results.len(), 1);
        assert!(!app.verify_results[0].ok);
        assert_eq!(app.verify_results[0].label, WORKER_DISCONNECTED_LABEL);
    }

    #[test]
    fn test_load_config_restores_state() {
        crate::config::with_temp_home(|_| {
            // Write a config with known values.
            let cfg = UserConfig {
                lang: Some("zh-CN".to_string()),
                mirror_strategy: Some("mirror-first".to_string()),
                selected_fonts: vec!["FiraCode".to_string(), "Hack".to_string()],
                last_engine: Some("starship".to_string()),
                last_preset: Some("pastel-powerline".to_string()),
                selected_tools: vec!["lazygit".to_string(), "btop".to_string()],
            };
            config::save(&cfg).unwrap();

            // Create a new App — it should load and apply the config.
            let app = App::new(env());

            assert_eq!(app.lang, Lang::Zh);
            assert_eq!(app.mirror_strategy, MirrorStrategy::MirrorsFirst);
            assert_eq!(
                app.selected_font_ids,
                ["FiraCode".to_string(), "Hack".to_string()]
                    .into_iter()
                    .collect::<HashSet<_>>()
            );
            assert_eq!(app.engine, Some(PromptEngineKind::Starship));
            assert_eq!(app.preset_id, Some("pastel-powerline".to_string()));
            assert_eq!(
                app.selected_tool_ids,
                ["lazygit".to_string(), "btop".to_string()]
                    .into_iter()
                    .collect::<HashSet<_>>()
            );
        });
    }

    #[test]
    fn test_save_config_preserves_state() {
        crate::config::with_temp_home(|_| {
            let mut app = App::new(env());
            app.lang = Lang::Zh;
            app.mirror_strategy = MirrorStrategy::MirrorsFirst;
            app.selected_font_ids = ["FiraCode".to_string(), "Hack".to_string()]
                .into_iter()
                .collect();
            app.engine = Some(PromptEngineKind::Starship);
            app.preset_id = Some("pastel-powerline".to_string());
            app.selected_tool_ids = ["lazygit".to_string(), "btop".to_string()]
                .into_iter()
                .collect();

            app.save_config();

            // Load back and verify.
            let loaded = config::load().unwrap();
            assert_eq!(loaded.lang, Some("zh-CN".to_string()));
            assert_eq!(loaded.mirror_strategy, Some("mirror-first".to_string()));
            assert_eq!(loaded.selected_fonts, vec!["FiraCode", "Hack"]);
            assert_eq!(loaded.last_engine, Some("starship".to_string()));
            assert_eq!(loaded.last_preset, Some("pastel-powerline".to_string()));
            assert_eq!(loaded.selected_tools, vec!["btop", "lazygit"]);
        });
    }

    #[test]
    fn test_dry_run_skips_install() {
        let mut app = App::new(env());
        app.dry_run = true;
        app.busy = false;

        // start_install should return immediately when dry_run is true.
        app.start_install();

        assert!(!app.busy, "busy should stay false in dry-run mode");
        assert!(app.install_outcomes.is_empty());
    }

    #[test]
    fn test_lang_override() {
        // classify should map locale strings to the correct Lang variant.
        let zh = Lang::classify("zh-CN");
        assert_eq!(zh, Some(Lang::Zh));

        let zh_utf8 = Lang::classify("zh_CN.UTF-8");
        assert_eq!(zh_utf8, Some(Lang::Zh));

        let en = Lang::classify("en");
        assert_eq!(en, Some(Lang::En));

        let en_us = Lang::classify("en_US");
        assert_eq!(en_us, Some(Lang::En));

        // Unknown locale should return None.
        let unknown = Lang::classify("fr");
        assert_eq!(unknown, None);
    }
}
