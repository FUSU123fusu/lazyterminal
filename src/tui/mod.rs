//! Terminal UI: rendering and input handling.
//!
//! Public entry points are [`draw`] (called each frame) and [`handle_input`]
//! (called on each crossterm event). Rendering is split across submodules:
//! [`render`] for stage-specific screens and [`header`] for chrome.
//!
//! All user-facing text is sourced from [`crate::i18n::Text`] and rendered
//! with the current [`crate::i18n::Lang`] (selected on the Language stage).

mod header;
mod render;

use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::Frame;

use crate::state::{App, AppEvent, Stage};

use self::header::{draw_footer, draw_header, draw_help_popup};
use self::render::{
    draw_done, draw_engine, draw_fonts, draw_language, draw_mirror, draw_preset, draw_review,
    draw_run, draw_tools, draw_verify, draw_welcome,
};

// Mutable per-screen cursor state lives here. The App doesn't track list
// indices because they're UI-only. We keep a small cache in thread-locals.
thread_local! {
    pub(super) static CURSORS: std::cell::RefCell<CursorState> = std::cell::RefCell::new(CursorState::default());
}

#[derive(Default)]
pub(super) struct CursorState {
    pub list: usize,
}

// ───────────────────────────── draw ─────────────────────────────

pub fn draw(f: &mut Frame, app: &mut App) {
    let area = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header
            Constraint::Min(5),    // body
            Constraint::Length(2), // footer hints
        ])
        .split(area);

    draw_header(f, app, chunks[0]);

    match app.stage {
        Stage::Language => draw_language(f, app, chunks[1]),
        Stage::Welcome => draw_welcome(f, app, chunks[1]),
        Stage::Mirror => draw_mirror(f, app, chunks[1]),
        Stage::Fonts => draw_fonts(f, app, chunks[1]),
        Stage::Engine => draw_engine(f, app, chunks[1]),
        Stage::Preset => draw_preset(f, app, chunks[1]),
        Stage::Tools => draw_tools(f, app, chunks[1]),
        Stage::Review => draw_review(f, app, chunks[1]),
        Stage::Run => draw_run(f, app, chunks[1]),
        Stage::Verify => draw_verify(f, app, chunks[1]),
        Stage::Done => draw_done(f, app, chunks[1]),
    }

    draw_footer(f, app, chunks[2]);

    if app.show_help {
        draw_help_popup(f, area, app.lang);
    }
}

// ───────────────────────── input ─────────────────────────

pub fn handle_input(app: &mut App, event: crossterm::event::Event) -> Option<AppEvent> {
    use crossterm::event::{Event, KeyEventKind};
    match event {
        // Only react to actual key presses. Terminals that report separate
        // Release/Repeat events (e.g. Windows Terminal with kitty keyboard
        // protocol) would otherwise fire each arrow press twice.
        Event::Key(k) if k.kind == KeyEventKind::Press => handle_key(app, k),
        Event::Resize(_, _) => None,
        _ => None,
    }
}

fn handle_key(app: &mut App, key: crossterm::event::KeyEvent) -> Option<AppEvent> {
    use crossterm::event::{KeyCode, KeyModifiers};
    use self::render::{wrap_next, wrap_prev};

    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return Some(AppEvent::Quit);
    }
    match key.code {
        KeyCode::Char('?') => {
            app.show_help = !app.show_help;
            return None;
        }
        KeyCode::Char('q') => {
            if app.stage == Stage::Done || app.stage == Stage::Language {
                return Some(AppEvent::Quit);
            }
            // On other stages, ignore accidental q presses.
            return None;
        }
        KeyCode::Char('r') => return Some(AppEvent::Restart),
        _ => {}
    }
    if app.show_help {
        if key.code == KeyCode::Esc || key.code == KeyCode::Enter {
            app.show_help = false;
        }
        return None;
    }
    if app.busy {
        return None;
    }

    match key.code {
        KeyCode::Enter => handle_enter(app),
        KeyCode::Esc => {
            if let Some(prev) = app.stage.prev() {
                if prev != app.stage {
                    app.go_to(prev);
                    reset_cursor();
                }
            }
            None
        }
        KeyCode::Down | KeyCode::Char('j') => {
            let len = selectable_len(app);
            CURSORS.with(|c| {
                let mut s = c.borrow_mut();
                s.list = wrap_next(s.list, len);
            });
            None
        }
        KeyCode::Up | KeyCode::Char('k') => {
            let len = selectable_len(app);
            CURSORS.with(|c| {
                let mut s = c.borrow_mut();
                s.list = wrap_prev(s.list, len);
            });
            None
        }
        KeyCode::Char(' ') => {
            handle_toggle(app);
            None
        }
        KeyCode::Char('t') => {
            if app.stage == Stage::Mirror && !app.skip_mirror_probe {
                app.start_probe();
            }
            None
        }
        _ => None,
    }
}

fn handle_enter(app: &mut App) -> Option<AppEvent> {
    use crate::i18n::Lang;
    use crate::state::MirrorStrategy;
    use self::render::{clamp, ENGINE_OPTIONS};

    match app.stage {
        Stage::Language => {
            let langs = Lang::all();
            let idx = CURSORS.with(|c| clamp(c.borrow().list, langs.len()));
            if let Some(&l) = langs.get(idx) {
                app.lang = l;
            }
            app.go_to(Stage::Welcome);
            reset_cursor();
            None
        }
        Stage::Welcome => {
            app.go_to(Stage::Mirror);
            None
        }
        Stage::Mirror => {
            let strategies = MirrorStrategy::all();
            let idx = CURSORS.with(|c| clamp(c.borrow().list, strategies.len()));
            if let Some(&s) = strategies.get(idx) {
                app.mirror_strategy = s;
            }
            if app.mirror_strategy == MirrorStrategy::AutoTest
                && app.probe_results.is_empty()
                && !app.skip_mirror_probe
            {
                app.start_probe();
                return None;
            }
            app.go_to(Stage::Fonts);
            reset_cursor();
            None
        }
        Stage::Fonts => {
            // Enter = confirm & advance. Use Space to toggle individual fonts.
            app.go_to(Stage::Engine);
            reset_cursor();
            None
        }
        Stage::Engine => {
            let engines = ENGINE_OPTIONS;
            let idx = CURSORS.with(|c| clamp(c.borrow().list, engines.len()));
            if let Some(&e) = engines.get(idx) {
                // Prevent selecting an engine incompatible with the current shell.
                if e.supported_shells().contains(&app.env.shell) {
                    app.engine = Some(e);
                    app.preset_id = None;
                    app.go_to(Stage::Preset);
                    reset_cursor();
                }
            }
            None
        }
        Stage::Preset => {
            let presets = app.presets_for_engine();
            let idx = CURSORS.with(|c| clamp(c.borrow().list, presets.len()));
            if let Some(p) = presets.get(idx) {
                app.preset_id = Some(p.id.to_string());
            }
            app.go_to(Stage::Tools);
            reset_cursor();
            None
        }
        Stage::Tools => {
            // Enter = confirm & advance. Use Space to toggle individual tools.
            app.go_to(Stage::Review);
            reset_cursor();
            None
        }
        Stage::Review => {
            if app.dry_run {
                app.go_to(Stage::Done);
            } else {
                app.start_install();
                app.go_to(Stage::Run);
            }
            None
        }
        Stage::Done => {
            app.save_config();
            Some(AppEvent::Restart)
        }
        Stage::Run | Stage::Verify => None,
    }
}

fn selectable_len(app: &App) -> usize {
    use crate::i18n::Lang;
    use crate::state::MirrorStrategy;
    use self::render::ENGINE_OPTIONS;

    match app.stage {
        Stage::Language => Lang::all().len(),
        Stage::Mirror => MirrorStrategy::all().len(),
        Stage::Fonts => app.fonts.len(),
        Stage::Engine => ENGINE_OPTIONS.len(),
        Stage::Preset => app.presets_for_engine().len(),
        Stage::Tools => visible_tool_indices(app).len(),
        _ => 0,
    }
}

fn handle_toggle(app: &mut App) {
    use self::render::clamp;

    match app.stage {
        Stage::Fonts => {
            let idx = CURSORS.with(|c| clamp(c.borrow().list, app.fonts.len()));
            if let Some(f) = app.fonts.get(idx) {
                app.toggle_font(f.id);
            }
        }
        Stage::Tools => {
            let flat = visible_tool_indices(app);
            let idx = CURSORS.with(|c| clamp(c.borrow().list, flat.len()));
            if let Some(&tool_idx) = flat.get(idx) {
                let id = app.tools[tool_idx].id;
                app.toggle_tool(id);
            }
        }
        _ => {}
    }
}

fn visible_tool_indices(app: &App) -> Vec<usize> {
    use crate::catalog::ToolCategory;
    let cats = [
        ToolCategory::ShellMultiplexer,
        ToolCategory::Filemanager,
        ToolCategory::PromptHelpers,
        ToolCategory::SystemInfo,
        ToolCategory::Git,
        ToolCategory::Process,
        ToolCategory::ModernCoreutils,
        ToolCategory::Search,
        ToolCategory::DirNavigation,
        ToolCategory::Preview,
        ToolCategory::Misc,
    ];
    cats.iter()
        .flat_map(|cat| {
            app.tools
                .iter()
                .enumerate()
                .filter(move |(_, t)| t.category == *cat)
                .map(|(i, _)| i)
        })
        .collect()
}

fn reset_cursor() {
    CURSORS.with(|c| {
        c.borrow_mut().list = 0;
    });
}

#[cfg(test)]
mod tests {
    use super::render::{wrap_next, wrap_prev};

    #[test]
    fn cursor_wraps_forward() {
        assert_eq!(wrap_next(0, 3), 1);
        assert_eq!(wrap_next(2, 3), 0);
        assert_eq!(wrap_next(0, 0), 0);
    }

    #[test]
    fn cursor_wraps_backward() {
        assert_eq!(wrap_prev(2, 3), 1);
        assert_eq!(wrap_prev(0, 3), 2);
        assert_eq!(wrap_prev(0, 0), 0);
    }
}