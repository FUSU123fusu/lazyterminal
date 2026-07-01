//! Stage-specific rendering functions.
//!
//! Each `draw_*` function renders one wizard stage. Color constants, shared
//! helpers, and style utilities are also defined here.

use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Gauge, List, ListItem, ListState, Paragraph, Wrap,
};
use ratatui::Frame;

use crate::catalog::ToolCategory;
use crate::i18n::{Lang, Text};
use crate::state::{App, MirrorStrategy};

// Nord palette.
pub(super) const C_BG: Color = Color::Rgb(46, 52, 64);
pub(super) const C_PANEL: Color = Color::Rgb(59, 66, 82);
pub(super) const C_FG: Color = Color::Rgb(236, 239, 244);
pub(super) const C_DIM: Color = Color::Rgb(163, 171, 184);
pub(super) const C_ACCENT: Color = Color::Rgb(136, 192, 208);
pub(super) const C_OK: Color = Color::Rgb(163, 190, 140);
pub(super) const C_WARN: Color = Color::Rgb(235, 203, 139);
pub(super) const C_ERR: Color = Color::Rgb(191, 97, 106);
pub(super) const C_PURPLE: Color = Color::Rgb(180, 142, 173);

/// All prompt engines shown in the Engine stage.
pub(super) const ENGINE_OPTIONS: &[crate::catalog::PromptEngineKind] = &[
    crate::catalog::PromptEngineKind::OhMyPosh,
    crate::catalog::PromptEngineKind::Starship,
    crate::catalog::PromptEngineKind::OhMyZsh,
    crate::catalog::PromptEngineKind::OhMyFish,
];

pub(super) fn clamp(v: usize, max: usize) -> usize {
    if max == 0 {
        0
    } else if v >= max {
        max - 1
    } else {
        v
    }
}

pub(super) fn wrap_next(v: usize, len: usize) -> usize {
    if len == 0 {
        0
    } else {
        (v + 1) % len
    }
}

pub(super) fn wrap_prev(v: usize, len: usize) -> usize {
    if len == 0 {
        0
    } else {
        (v + len - 1) % len
    }
}

/// Shorthand: render a Text key for the app's current language.
pub(super) fn t(app: &App, key: Text) -> String {
    key.render(app.lang)
}

// ───────────────────────── language ─────────────────────────

pub(super) fn draw_language(f: &mut Frame, app: &mut App, area: Rect) {
    let block = panel(t(app, Text::LanguageTitle));
    f.render_widget_stateful_placeholder(block, area);
    let inner = inner_margin(area, 1);

    let langs = Lang::all();
    super::CURSORS.with(|c| {
        let mut st = c.borrow_mut();
        st.list = clamp(st.list, langs.len());
        let detected = app.detected_lang;
        let mut items: Vec<ListItem> = langs
            .iter()
            .enumerate()
            .map(|(i, &l)| {
                let mark = if app.lang == l { "●" } else { "○" };
                // Each option shows its OWN self-name so navigation works in any
                // language; plus the detected marker.
                let det = if l == detected {
                    format!("  ({})", t(app, Text::LanguageDetected(detected)))
                } else {
                    String::new()
                };
                let style = if app.lang == l {
                    Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD)
                } else if i == st.list {
                    Style::default().fg(C_FG).add_modifier(Modifier::REVERSED)
                } else {
                    Style::default().fg(C_FG)
                };
                ListItem::new(Line::from(Span::styled(
                    format!(" {mark}  {}{det}", l.self_name()),
                    style,
                )))
            })
            .collect();
        let _ = &mut items;
        let list = List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .title(t(app, Text::LanguageTitle))
                .border_style(border()),
        );
        let mut state = ListState::default();
        state.select(Some(st.list));
        f.render_stateful_widget(list, inner, &mut state);
    });

    let intro_area = Rect::new(inner.x, inner.y, inner.width, 3);
    let intro = Paragraph::new(vec![
        Line::from(Span::styled(
            t(app, Text::LanguageIntro),
            Style::default().fg(C_DIM),
        )),
        Line::from(""),
    ]);
    f.render_widget(intro, intro_area);
}

// ───────────────────────── welcome ─────────────────────────

pub(super) fn draw_welcome(f: &mut Frame, app: &mut App, area: Rect) {
    let block = panel(t(app, Text::WelcomeTitle));
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("  {}", Text::AppName.render(app.lang)),
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("  {}", t(app, Text::WelcomeTagline)),
            Style::default().fg(C_DIM),
        )),
        Line::from(""),
        Line::from(Span::raw(format!("  {}", t(app, Text::WelcomeThisWizard)))),
        Line::from(Span::styled(
            format!("   1.  {}", t(app, Text::WelcomeStepFonts)),
            Style::default().fg(C_FG),
        )),
        Line::from(Span::styled(
            format!("   2.  {}", t(app, Text::WelcomeStepMirror)),
            Style::default().fg(C_FG),
        )),
        Line::from(Span::styled(
            format!("   3.  {}", t(app, Text::WelcomeStepEngine)),
            Style::default().fg(C_FG),
        )),
        Line::from(Span::styled(
            format!("   4.  {}", t(app, Text::WelcomeStepPreset)),
            Style::default().fg(C_FG),
        )),
        Line::from(Span::styled(
            format!("   5.  {}", t(app, Text::WelcomeStepTools)),
            Style::default().fg(C_FG),
        )),
        Line::from(Span::styled(
            format!("   6.  {}", t(app, Text::WelcomeStepVerify)),
            Style::default().fg(C_FG),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!("  {}", t(app, Text::WelcomeDetectedEnv)),
            Style::default().fg(C_ACCENT),
        )),
        Line::from(Span::styled(
            format!("   {}", app.env.summary(app.lang)),
            Style::default().fg(C_FG),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!("  {}", t(app, Text::WelcomePressEnter)),
            Style::default().fg(C_OK).add_modifier(Modifier::BOLD),
        )),
    ];
    let p = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .block(block);
    f.render_widget(p, area);
}

// ───────────────────────── mirror ─────────────────────────

pub(super) fn draw_mirror(f: &mut Frame, app: &mut App, area: Rect) {
    let block = panel(t(app, Text::MirrorTitle));
    f.render_widget_stateful_placeholder(block, area);
    let inner = inner_margin(area, 1);
    let cols = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Length(MirrorStrategy::all().len() as u16 + 2),
            Constraint::Min(3),
        ])
        .split(inner);

    let intro = Paragraph::new(vec![
        Line::from(Span::styled(
            t(app, Text::MirrorIntro),
            Style::default().fg(C_DIM),
        )),
        Line::from(""),
    ]);
    f.render_widget(intro, cols[0]);

    let strategies = MirrorStrategy::all();
    super::CURSORS.with(|c| {
        let mut st = c.borrow_mut();
        st.list = clamp(st.list, strategies.len());
        let items: Vec<ListItem> = strategies
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let mark = if app.mirror_strategy == *s {
                    "●"
                } else {
                    "○"
                };
                let style = if app.mirror_strategy == *s {
                    Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD)
                } else if i == st.list {
                    Style::default().fg(C_FG).add_modifier(Modifier::REVERSED)
                } else {
                    Style::default().fg(C_FG)
                };
                ListItem::new(Line::from(Span::styled(
                    format!(" {mark}  {}", s.label(app.lang)),
                    style,
                )))
            })
            .collect();
        let list = List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .title(t(app, Text::Strategy))
                .border_style(border()),
        );
        let mut state = ListState::default();
        state.select(Some(st.list));
        f.render_stateful_widget(list, cols[1], &mut state);
    });

    let probe_text = if app.probe_running {
        t(app, Text::MirrorProbing)
    } else if app.probe_results.is_empty() {
        t(app, Text::MirrorPressT)
    } else {
        t(app, Text::MirrorResultsHeader)
    };
    let mut lines = vec![Line::from(Span::styled(
        probe_text,
        Style::default().fg(C_WARN),
    ))];
    for r in &app.probe_results {
        let color = if r.reachable { C_OK } else { C_ERR };
        let ms = if r.ms > 0 {
            format!("{} ms", r.ms)
        } else {
            "—".into()
        };
        let status = r
            .status
            .map(|s| format!("HTTP {s}"))
            .unwrap_or_else(|| t(app, Text::MirrorNoResponse));
        lines.push(Line::from(Span::styled(
            format!("  {} {:<28} {:>8}   {}", r.ok_label(), r.url, ms, status),
            Style::default().fg(color),
        )));
    }
    if app.mirror_strategy == MirrorStrategy::AutoTest && app.probe_results.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("  {}", t(app, Text::MirrorAutoTestHint)),
            Style::default().fg(C_WARN),
        )));
    }
    let p = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(t(app, Text::Reachability))
            .border_style(border()),
    );
    f.render_widget(p, cols[2]);
}

// ───────────────────────── fonts ─────────────────────────

pub(super) fn draw_fonts(f: &mut Frame, app: &mut App, area: Rect) {
    let block = panel(t(app, Text::FontsTitle));
    f.render_widget_stateful_placeholder(block, area);
    let inner = inner_margin(area, 1);
    let cols = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(2)])
        .split(inner);

    super::CURSORS.with(|c| {
        let mut st = c.borrow_mut();
        st.list = clamp(st.list, app.fonts.len());
        let items: Vec<ListItem> = app
            .fonts
            .iter()
            .enumerate()
            .map(|(i, font)| {
                let mark = if app.selected_font_ids.contains(font.id) {
                    "☑"
                } else {
                    "☐"
                };
                let kind = match font.kind {
                    crate::catalog::FontKind::NerdFont => t(app, Text::FontKindNerd),
                    crate::catalog::FontKind::CodingFont => t(app, Text::FontKindPlain),
                };
                let style = if i == st.list {
                    Style::default().fg(C_FG).add_modifier(Modifier::REVERSED)
                } else {
                    Style::default().fg(C_FG)
                };
                let head = format!(" {mark} [{kind:>5}]  {}", font.name_i18n(app.lang));
                let mut lines = vec![Line::from(Span::styled(head, style))];
                if i == st.list {
                    lines.push(Line::from(Span::styled(
                        format!("          {}", font.note_i18n(app.lang)),
                        Style::default().fg(C_DIM),
                    )));
                }
                ListItem::new(lines)
            })
            .collect();
        let list = List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .title(t(
                    app,
                    Text::FontsSelected(app.selected_font_ids.len() as u16),
                ))
                .border_style(border()),
        );
        let mut state = ListState::default();
        state.select(Some(st.list));
        f.render_stateful_widget(list, cols[0], &mut state);
    });

    let hint = Paragraph::new(vec![Line::from(Span::styled(
        format!("  {}", t(app, Text::FontsHint)),
        Style::default().fg(C_DIM),
    ))]);
    f.render_widget(hint, cols[1]);
}

// ───────────────────────── engine ─────────────────────────

pub(super) fn draw_engine(f: &mut Frame, app: &mut App, area: Rect) {
    let block = panel(t(app, Text::EngineTitle));
    f.render_widget_stateful_placeholder(block, area);
    let inner = inner_margin(area, 1);
    let engines = ENGINE_OPTIONS;
    super::CURSORS.with(|c| {
        let mut st = c.borrow_mut();
        st.list = clamp(st.list, engines.len());
        let items: Vec<ListItem> = engines
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let supported = e.supported_shells().contains(&app.env.shell);
                let mark = if app.engine == Some(*e) { "●" } else { "○" };
                let compat = if supported {
                    String::new()
                } else {
                    t(app, Text::EngineNotForShell)
                };
                let style = if !supported {
                    Style::default().fg(Color::DarkGray)
                } else if app.engine == Some(*e) {
                    Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD)
                } else if i == st.list {
                    Style::default().fg(C_FG).add_modifier(Modifier::REVERSED)
                } else {
                    Style::default().fg(C_FG)
                };
                let mut lines = vec![Line::from(Span::styled(
                    format!(" {mark}  {}{compat}", e.label_i18n(app.lang)),
                    style,
                ))];
                if i == st.list {
                    lines.push(Line::from(Span::styled(
                        format!("      {}", e.description_i18n(app.lang)),
                        Style::default().fg(C_DIM),
                    )));
                }
                ListItem::new(lines)
            })
            .collect();
        let list = List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .title(t(app, Text::EngineTitle))
                .border_style(border()),
        );
        let mut state = ListState::default();
        state.select(Some(st.list));
        f.render_stateful_widget(list, inner, &mut state);
    });
}

// ───────────────────────── preset ─────────────────────────

pub(super) fn draw_preset(f: &mut Frame, app: &mut App, area: Rect) {
    let block = panel(t(app, Text::PresetTitle));
    f.render_widget_stateful_placeholder(block, area);
    let inner = inner_margin(area, 1);
    let presets = app.presets_for_engine();
    super::CURSORS.with(|c| {
        let mut st = c.borrow_mut();
        st.list = clamp(st.list, presets.len());
        let items: Vec<ListItem> = presets
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let mark = if app.preset_id.as_deref() == Some(p.id) {
                    "●"
                } else {
                    "○"
                };
                let style = if app.preset_id.as_deref() == Some(p.id) {
                    Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD)
                } else if i == st.list {
                    Style::default().fg(C_FG).add_modifier(Modifier::REVERSED)
                } else {
                    Style::default().fg(C_FG)
                };
                let mut lines = vec![Line::from(Span::styled(
                    format!(" {mark}  {}", p.name_i18n(app.lang)),
                    style,
                ))];
                if i == st.list {
                    lines.push(Line::from(Span::styled(
                        format!("      {}", p.note_i18n(app.lang)),
                        Style::default().fg(C_DIM),
                    )));
                }
                ListItem::new(lines)
            })
            .collect();
        let title = match app.engine {
            Some(e) => Text::PresetFor(e.label_i18n(app.lang)).render(app.lang),
            None => t(app, Text::PresetTitle),
        };
        let list = List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .title(title)
                .border_style(border()),
        );
        let mut state = ListState::default();
        state.select(Some(st.list));
        f.render_stateful_widget(list, inner, &mut state);
    });
}

// ───────────────────────── tools ─────────────────────────

pub(super) fn draw_tools(f: &mut Frame, app: &mut App, area: Rect) {
    let block = panel(t(app, Text::ToolsTitle));
    f.render_widget_stateful_placeholder(block, area);
    let inner = inner_margin(area, 1);
    let flat = super::visible_tool_indices(app);

    let mut lines: Vec<Line> = Vec::new();
    let mut selected_line_idx = 0usize;
    super::CURSORS.with(|c| {
        let mut st = c.borrow_mut();
        st.list = clamp(st.list, flat.len());
        let mut last_cat: Option<ToolCategory> = None;
        for (row, &tool_idx) in flat.iter().enumerate() {
            let tool = &app.tools[tool_idx];
            if last_cat != Some(tool.category) {
                lines.push(Line::from(Span::styled(
                    format!(" {}", tool.category.label_i18n(app.lang)),
                    Style::default().fg(C_PURPLE).add_modifier(Modifier::BOLD),
                )));
                last_cat = Some(tool.category);
            }
            if row == st.list {
                selected_line_idx = lines.len();
            }
            let mark = if app.selected_tool_ids.contains(tool.id) {
                "☑"
            } else {
                "☐"
            };
            let avail = !tool.commands_for(&app.env.os).is_empty();
            let installed = app.installed_tools.get(tool.id).and_then(|v| v.as_deref());
            let tag = if let Some(bin) = installed {
                t(app, Text::ToolsInstalled(bin.to_string()))
            } else if avail {
                String::new()
            } else {
                t(app, Text::ToolsManual)
            };
            let style = if row == st.list {
                Style::default().fg(C_FG).add_modifier(Modifier::REVERSED)
            } else if installed.is_some() {
                Style::default().fg(C_DIM)
            } else {
                Style::default().fg(C_FG)
            };
            lines.push(Line::from(Span::styled(
                format!(
                    "   {mark} {}{tag} — {}",
                    tool.name_i18n(app.lang),
                    tool.summary_i18n(app.lang)
                ),
                style,
            )));
        }
    });
    let max_lines = inner.height.saturating_sub(2) as usize;
    if max_lines > 0 && lines.len() > max_lines {
        let offset = if selected_line_idx >= max_lines {
            selected_line_idx + 1 - max_lines
        } else {
            0
        };
        lines = lines.into_iter().skip(offset).take(max_lines).collect();
    }

    let p = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(t(
                app,
                Text::ToolsSelected(app.selected_tool_ids.len() as u16),
            ))
            .border_style(border()),
    );
    f.render_widget(p, inner);
}

// ───────────────────────── review ─────────────────────────

pub(super) fn draw_review(f: &mut Frame, app: &mut App, area: Rect) {
    let title = if app.dry_run {
        format!("{} (dry-run)", t(app, Text::ReviewTitle))
    } else {
        t(app, Text::ReviewTitle)
    };
    let block = panel(title);
    f.render_widget_stateful_placeholder(block, area);
    let inner = inner_margin(area, 1);
    let mut lines: Vec<Line> = vec![Line::from(Span::styled(
        t(
            app,
            Text::ReviewMirrorStrategy(app.mirror_strategy.label(app.lang)),
        ),
        Style::default().fg(C_FG),
    ))];
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(app, Text::ReviewFonts),
        Style::default().fg(C_ACCENT),
    )));
    if app.selected_fonts().is_empty() {
        lines.push(Line::from(Span::styled(
            format!("  {}", t(app, Text::None_)),
            Style::default().fg(C_DIM),
        )));
    }
    for fnt in app.selected_fonts() {
        lines.push(Line::from(format!("  • {}", fnt.name_i18n(app.lang))));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(app, Text::ReviewPrompt),
        Style::default().fg(C_ACCENT),
    )));
    lines.push(Line::from(format!(
        "  • {}",
        app.engine
            .map(|e| e.label_i18n(app.lang))
            .unwrap_or_else(|| t(app, Text::None_))
    )));
    if let Some(p) = app.selected_preset() {
        lines.push(Line::from(t(
            app,
            Text::ReviewPreset(p.name_i18n(app.lang)),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(app, Text::ReviewTools),
        Style::default().fg(C_ACCENT),
    )));
    if app.selected_tools().is_empty() {
        lines.push(Line::from(Span::styled(
            format!("  {}", t(app, Text::None_)),
            Style::default().fg(C_DIM),
        )));
    }
    for tool in app.selected_tools() {
        lines.push(Line::from(format!("  • {}", tool.name_i18n(app.lang))));
    }
    lines.push(Line::from(""));
    if app.busy {
        lines.push(Line::from(Span::styled(
            t(app, Text::ReviewInstalling),
            Style::default().fg(C_WARN),
        )));
    } else if app.dry_run {
        lines.push(Line::from(Span::styled(
            format!("{} (dry-run)", t(app, Text::ReviewPressEnter)),
            Style::default().fg(C_WARN).add_modifier(Modifier::BOLD),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            t(app, Text::ReviewPressEnter),
            Style::default().fg(C_OK).add_modifier(Modifier::BOLD),
        )));
    }
    let p = Paragraph::new(lines).wrap(Wrap { trim: false }).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(border()),
    );
    f.render_widget(p, inner);
}

// ───────────────────────── run / verify / done ─────────────────────────

pub(super) fn draw_run(f: &mut Frame, app: &mut App, area: Rect) {
    let block = panel(t(app, Text::InstallTitle));
    f.render_widget_stateful_placeholder(block, area);
    let inner = inner_margin(area, 1);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(3)])
        .split(inner);
    let total = app.progress.total.max(1);
    let pct = if app.progress.total == 0 {
        0
    } else {
        (app.progress.done_count * 100 / total).min(100)
    };
    let gauge = Gauge::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(t(app, Text::Progress))
                .border_style(border()),
        )
        .gauge_style(Style::default().fg(C_ACCENT))
        .percent(pct as u16);
    f.render_widget(gauge, chunks[0]);

    let log_lines: Vec<Line> = app
        .progress
        .log
        .iter()
        .rev()
        .take(chunks[1].height.saturating_sub(2) as usize)
        .rev()
        .map(|l| Line::from(Span::styled(l.clone(), Style::default().fg(C_DIM))))
        .collect();
    let p = Paragraph::new(log_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(t(app, Text::Log))
            .border_style(border()),
    );
    f.render_widget(p, chunks[1]);
}

pub(super) fn draw_verify(f: &mut Frame, app: &mut App, area: Rect) {
    let block = panel(t(app, Text::VerifyTitle));
    f.render_widget_stateful_placeholder(block, area);
    let inner = inner_margin(area, 1);
    let mut lines = vec![
        Line::from(Span::styled(
            t(app, Text::VerifyPending),
            Style::default().fg(C_WARN),
        )),
        Line::from(""),
    ];
    if !app.verify_results.is_empty() {
        lines.clear();
        lines.push(Line::from(Span::styled(
            t(app, Text::VerifyComplete),
            Style::default().fg(C_OK),
        )));
        lines.push(Line::from(""));
    }
    for r in &app.verify_results {
        let color = if r.ok { C_OK } else { C_ERR };
        lines.push(Line::from(Span::styled(
            format!("  {} {} — {}", r.ok_label(), r.label, r.detail),
            Style::default().fg(color),
        )));
    }
    let p = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(border()),
    );
    f.render_widget(p, inner);
}

pub(super) fn draw_done(f: &mut Frame, app: &mut App, area: Rect) {
    let block = panel(t(app, Text::DoneTitle));
    f.render_widget_stateful_placeholder(block, area);
    let inner = inner_margin(area, 1);
    let pass = app.verify_pass();
    let fail = app.verify_fail();
    let applied = app.applied_count();
    let manual = app.manual_count();
    let headline = if fail == 0 && manual == 0 {
        Text::DoneAllPassed
    } else if manual > 0 {
        Text::DoneMostly
    } else {
        Text::DoneFailed
    };
    let headline_color = if fail == 0 && manual == 0 {
        C_OK
    } else if manual > 0 {
        C_WARN
    } else {
        C_ERR
    };

    let mut lines = vec![
        Line::from(Span::styled(
            t(app, headline),
            Style::default()
                .fg(headline_color)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(t(app, Text::DoneApplied(applied))),
        Line::from(t(app, Text::DoneManual(manual))),
        Line::from(t(app, Text::DoneVerifyOk(pass))),
        Line::from(t(app, Text::DoneVerifyFail(fail))),
        Line::from(""),
    ];

    let pending: Vec<_> = app
        .install_outcomes
        .iter()
        .filter(|o| {
            o.status == crate::install::Status::ManualRequired
                || o.status == crate::install::Status::Failed
        })
        .collect();
    if !pending.is_empty() {
        lines.push(Line::from(Span::styled(
            t(app, Text::DoneAttention),
            Style::default().fg(C_WARN),
        )));
        for o in pending {
            lines.push(Line::from(Span::styled(
                format!("  • {}: {}", o.label, o.detail),
                Style::default().fg(C_FG),
            )));
        }
        lines.push(Line::from(""));
    }

    let failed: Vec<_> = app.verify_results.iter().filter(|r| !r.ok).collect();
    if !failed.is_empty() {
        lines.push(Line::from(Span::styled(
            t(app, Text::DoneVerifyFailures),
            Style::default().fg(C_ERR),
        )));
        for r in failed {
            lines.push(Line::from(format!("  • {}: {}", r.label, r.detail)));
        }
        lines.push(Line::from(""));
    }

    lines.push(Line::from(Span::styled(
        t(app, Text::DoneRestart),
        Style::default().fg(C_ACCENT),
    )));
    let p = Paragraph::new(lines).wrap(Wrap { trim: false }).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(border()),
    );
    f.render_widget(p, inner);
}

// ───────────────────────── styling helpers ─────────────────────────

pub(super) fn panel(title: String) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(border())
        .style(Style::default().bg(C_BG).fg(C_FG))
        .title(
            Span::from(format!(" {title} "))
                .style(Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD)),
        )
}

pub(super) fn border() -> Style {
    Style::default().fg(C_PANEL)
}

pub(super) fn inner_margin(area: Rect, margin: u16) -> Rect {
    if area.width <= 2 * margin || area.height <= 2 * margin {
        return area;
    }
    Rect::new(
        area.x + margin,
        area.y + margin,
        area.width - 2 * margin,
        area.height - 2 * margin,
    )
}

pub(super) trait FrameExt {
    fn render_widget_stateful_placeholder(&mut self, block: Block<'_>, area: Rect);
}
impl FrameExt for Frame<'_> {
    fn render_widget_stateful_placeholder(&mut self, block: Block<'_>, area: Rect) {
        let p = Paragraph::new("").block(block);
        self.render_widget(p, area);
    }
}