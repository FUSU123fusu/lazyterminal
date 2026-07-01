//! lazyterminal — an interactive terminal beautification wizard.
//!
//! See [`app`] for the wizard state machine and [`tui`] for the rendering layer.

mod catalog;
mod cli;
mod config;
mod detect;
mod fsx;
mod gpg;
mod http;
mod i18n;
mod install;
mod presets;
mod state;
mod tui;
mod verify;
mod verify_download;

use std::io;

use clap::Parser;

use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};

use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use crate::cli::Cli;
use crate::i18n::Lang;
use crate::state::{App, AppEvent, Stage};

fn main() -> io::Result<()> {
    // Bootstrap: detect environment up front so every stage has it.
    let env = detect::Environment::detect();
    let cli = Cli::parse();
    let mut app = App::new(env);
    apply_cli_overrides(&mut app, &cli);

    run_tui(app)
}

/// Apply CLI flags to wizard state. CLI values take precedence over both
/// auto-detected defaults and config-file settings.
fn apply_cli_overrides(app: &mut App, cli: &Cli) {
    // ── config file (applied first so CLI flags can override it) ──
    if let Some(cfg_path) = &cli.config {
        if let Ok(cfg) = config::load_from(cfg_path) {
            if let Some(ref lang_str) = cfg.lang {
                if let Some(l) = Lang::classify(lang_str) {
                    app.lang = l;
                    app.detected_lang = l;
                }
            }
            if let Some(ref strategy) = cfg.mirror_strategy {
                use crate::state::MirrorStrategy;
                let s = match strategy.as_str() {
                    "direct" => MirrorStrategy::DirectOnly,
                    "mirror-first" => MirrorStrategy::MirrorsFirst,
                    "test-it" => MirrorStrategy::AutoTest,
                    _ => MirrorStrategy::GithubThenMirrors,
                };
                app.mirror_strategy = s;
            }
            for f in &cfg.selected_fonts {
                app.selected_font_ids.insert(f.clone());
            }
            if let Some(ref engine) = cfg.last_engine {
                use crate::catalog::PromptEngineKind;
                let e = match engine.as_str() {
                    "oh-my-posh" => PromptEngineKind::OhMyPosh,
                    "starship" => PromptEngineKind::Starship,
                    "oh-my-zsh" => PromptEngineKind::OhMyZsh,
                    "oh-my-fish" => PromptEngineKind::OhMyFish,
                    _ => return,
                };
                app.engine = Some(e);
            }
            app.preset_id = cfg.last_preset.clone();
            for t in &cfg.selected_tools {
                app.selected_tool_ids.insert(t.clone());
            }
        }
    }

    // ── dry-run ──
    if cli.dry_run {
        app.dry_run = true;
    }

    // ── no-color ──
    if cli.no_color {
        app.no_color = true;
    }

    // ── language ──
    if let Some(ref lang_str) = cli.lang {
        if let Some(l) = Lang::classify(lang_str) {
            app.lang = l;
            app.detected_lang = l;
        }
    }

    // ── skip mirror probe ──
    if cli.skip_mirror_probe {
        app.skip_mirror_probe = true;
        app.probe_results.clear();
    }
}

fn run_tui(mut app: App) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = app_main_loop(&mut terminal, &mut app);

    // Always restore the terminal, even on error.
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn app_main_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| tui::draw(f, app))?;

        // Block briefly for the first event so we don't busy-loop, then drain
        // the entire backlog in one pass. Processing every pending event per
        // frame prevents input from piling up and feeling laggy/"double".
        if crossterm::event::poll(std::time::Duration::from_millis(100))? {
            loop {
                let ev = crossterm::event::read()?;
                if let Some(app_event) = tui::handle_input(app, ev) {
                    match app_event {
                        AppEvent::Quit => return Ok(()),
                        AppEvent::Restart => {
                            app.reset_to(Stage::Welcome);
                        }
                    }
                }
                // No more events queued? Stop draining and redraw.
                if !crossterm::event::poll(std::time::Duration::ZERO)? {
                    break;
                }
            }
        }

        // Drain background worker outcomes (mirror probe / install / verify).
        app.poll_worker();
    }
}
