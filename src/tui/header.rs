//! Header, footer, and help popup rendering.
//!
//! These are the chrome elements drawn on every screen frame.

use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};
use ratatui::Frame;

use crate::i18n::{Lang, Text};
use crate::state::{App, Stage};

use super::render::{t, C_ACCENT, C_BG, C_DIM, C_FG, C_PANEL, C_PURPLE};

pub(super) fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let stages = Stage::all();
    let mut spans: Vec<Span> = Vec::new();
    spans.push(Span::styled(
        format!(" {} ", Text::AppName.render(app.lang)),
        Style::default().fg(C_PURPLE).add_modifier(Modifier::BOLD),
    ));
    spans.push(Span::raw(" "));
    for (i, s) in stages.iter().enumerate() {
        let is_current = *s == app.stage;
        let style = if is_current {
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(C_DIM)
        };
        let prefix = if is_current { "▶ " } else { "  " };
        spans.push(Span::styled(
            format!("{prefix}{}", s.label(app.lang)),
            style,
        ));
        if i + 1 < stages.len() {
            spans.push(Span::raw(" › "));
        }
    }
    let line = Line::from(spans);
    let p = Paragraph::new(line).block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(C_PANEL))
            .style(Style::default().bg(C_BG).fg(C_FG)),
    );
    f.render_widget(p, area);
}

pub(super) fn draw_footer(f: &mut Frame, app: &App, area: Rect) {
    let env_line = app.env.summary(app.lang);
    let hints = match app.stage {
        Stage::Welcome => t(app, Text::HintWelcome),
        Stage::Done => t(app, Text::HintDone),
        Stage::Language => t(app, Text::HintLangStage),
        _ => {
            if app.busy {
                t(app, Text::HintBusy)
            } else {
                t(app, Text::HintDefault)
            }
        }
    };
    let lines = vec![
        Line::from(Span::styled(
            format!(" {env_line}"),
            Style::default().fg(C_DIM),
        )),
        Line::from(Span::styled(
            format!(" {hints}"),
            Style::default().fg(C_DIM),
        )),
    ];
    let p = Paragraph::new(lines).style(Style::default().bg(C_BG).fg(C_DIM));
    f.render_widget(p, area);
}

pub(super) fn draw_help_popup(f: &mut Frame, area: Rect, lang: Lang) {
    let w = 52.min(area.width);
    let h = 14.min(area.height);
    let x = area.x + (area.width - w) / 2;
    let y = area.y + (area.height - h) / 2;
    let popup = Rect::new(x, y, w, h);
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("  {}", Text::Keys.render(lang)),
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Text::HelpMove.render(lang)),
        Line::from(Text::HelpToggle.render(lang)),
        Line::from(Text::HelpConfirm.render(lang)),
        Line::from(Text::HelpBack.render(lang)),
        Line::from(Text::HelpTest.render(lang)),
        Line::from(Text::HelpRestart.render(lang)),
        Line::from(Text::HelpToggleHelp.render(lang)),
        Line::from(Text::HelpQuit.render(lang)),
    ];
    let p = Paragraph::new(lines)
        .style(Style::default().bg(C_BG).fg(C_FG))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(C_ACCENT))
                .title(Text::Help.render(lang)),
        );
    f.render_widget(p, popup);
}