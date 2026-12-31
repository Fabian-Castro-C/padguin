//! Draws the screen. Uses only the colors of the terminal's own theme.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Padding, Paragraph, Wrap};

use super::app::{App, Message};
use crate::protocol::power::{FULL, Power};
use crate::status::{Controller, Emulators, Player};

const KEYS: [(&str, &str); 12] = [
    ("↑↓", "choose"),
    ("< >", "reorder"),
    ("m", "gamepad"),
    ("M", "for all"),
    ("j", "join"),
    ("s", "split"),
    ("p", "pair"),
    ("←→", "vibration"),
    ("e", "emulators"),
    ("a", "autostart"),
    ("x", "stop"),
    ("q", "close"),
];

pub fn draw(frame: &mut Frame, app: &App) {
    let [body, message, keys] = Layout::vertical([
        Constraint::Min(5),
        Constraint::Length(2),
        Constraint::Length(2),
    ])
    .horizontal_margin(1)
    .areas(frame.area());

    let autostart = if app.autostart { "on" } else { "off" };
    let game = app.status.game.iter().map(|g| format!(" Playing {g} "));
    let block = Block::bordered()
        .border_style(Style::new().dim())
        .title(" sw2pad ".bold())
        .title(Line::from(game.collect::<String>()).right_aligned())
        .title_bottom(format!(" vibration {} ", app.status.vibration))
        .title_bottom(emulators(app.status.emulators))
        .title_bottom(Line::from(format!(" autostart {autostart} ")).right_aligned())
        .padding(Padding::uniform(1));
    frame.render_widget(players(app).block(block), body);
    frame.render_widget(announcement(app), message);
    draw_keys(frame, keys);
}

fn emulators<'a>(emulators: Emulators) -> Line<'a> {
    match emulators {
        Emulators::Off => " emulators off ".into(),
        Emulators::Ready(_) => " emulators on ".into(),
        Emulators::Blocked(port) => Line::from(format!(" emulators: port {port} in use ")).red(),
    }
}

fn players(app: &App) -> Paragraph<'_> {
    let mut lines = Vec::new();
    for problem in &app.status.problems {
        lines.extend([Line::from(problem.as_str()).red(), Line::default()]);
    }
    for player in &app.status.players {
        lines.extend(entry(app, player));
        lines.push(Line::default());
    }
    if app.status.players.is_empty() {
        lines.push("No controllers connected.".into());
        lines.push("Press any button on a paired one, or hold Sync on a new one.".into());
    }
    Paragraph::new(lines).wrap(Wrap { trim: false })
}

/// One line for the player and one for each of their controllers.
fn entry<'a>(app: &App, player: &Player) -> Vec<Line<'a>> {
    let is_selected = app.selected == player.number;
    let marker = if is_selected { "▸ " } else { "  " };
    let mut title = vec![
        Span::from(marker).cyan(),
        Span::from(format!("Player {}", player.number)).bold(),
        Span::from(format!("  {} gamepad", player.mode.label())).dim(),
    ];
    if app.joining == Some(player.number) {
        title.push("  joining...".yellow());
    }
    if is_selected {
        title[1] = title[1].clone().cyan();
    }
    let controllers = player.controllers.iter().map(controller);
    std::iter::once(title.into()).chain(controllers).collect()
}

fn controller<'a>(controller: &Controller) -> Line<'a> {
    let mut line = vec![Span::from(format!("    {:<18}", controller.model.label()))];
    if let Some(power) = controller.power {
        line.extend(battery(power));
    }
    if !controller.paired {
        line.push("  not paired".yellow());
    }
    line.into()
}

fn battery<'a>(power: Power) -> [Span<'a>; 3] {
    let bar = |length: u8| "━".repeat(length.into());
    let color = if power.is_low() {
        Style::new().red()
    } else {
        Style::new().green()
    };
    [
        Span::styled(bar(power.level), color),
        bar(FULL - power.level).dim(),
        Span::from(format!(" {power}")),
    ]
}

fn announcement(app: &App) -> Paragraph<'_> {
    let line = match &app.message {
        Some(Message::Info(text)) => Line::from(text.as_str()),
        Some(Message::Error(text)) => Line::from(text.as_str()).red(),
        Some(Message::Question(text, _)) => Line::from(format!("{text} (y/n)")).yellow(),
        None if app.joining.is_some() => {
            Line::from("Choose the other Joy-Con and press j. Esc cancels.").yellow()
        }
        None => Line::default(),
    };
    Paragraph::new(line).wrap(Wrap { trim: true })
}

fn draw_keys(frame: &mut Frame, area: Rect) {
    // No-break spaces keep each key next to what it does.
    let keys = KEYS.iter().flat_map(|&(key, does)| {
        let does = format!("\u{a0}{}", does.replace(' ', "\u{a0}"));
        [key.cyan(), does.dim(), "   ".into()]
    });
    let line: Line = keys.collect();
    frame.render_widget(Paragraph::new(line).wrap(Wrap { trim: true }), area);
}

#[cfg(test)]
#[path = "../../tests/screen/view.rs"]
mod tests;
