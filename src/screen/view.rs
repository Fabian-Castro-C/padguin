//! Draws the screen. Uses only the colors of the terminal's own theme.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Padding, Paragraph, Wrap};

use super::app::{App, Message};
use super::hints::{self, Hint};
use super::settings::view as settings;
use crate::protocol::power::{FULL, Power};
use crate::status::{Controller, Emulators, Player};

const MARGIN: u16 = 1;
const HINTS: [Hint; 17] = [
    ("↑↓", "choose"),
    ("< >", "reorder"),
    ("m", "gamepad"),
    ("M", "all"),
    ("j", "join"),
    ("J", "all"),
    ("s", "split"),
    ("S", "all"),
    ("p", "pair"),
    ("f", "find"),
    ("d", "disconnect"),
    ("←→", "vibration"),
    ("e", "emulators"),
    ("a", "autostart"),
    ("c", "settings"),
    ("x", "stop"),
    ("q", "close"),
];

pub fn draw(frame: &mut Frame, app: &App) {
    let hints = match app.settings {
        Some(_) => &settings::HINTS[..],
        None => &HINTS,
    };
    let hints = hints::lines(hints, frame.area().width.saturating_sub(2 * MARGIN));
    let [body, message, keys] = Layout::vertical([
        Constraint::Min(5),
        Constraint::Length(2),
        Constraint::Length(hints.len() as u16),
    ])
    .horizontal_margin(MARGIN)
    .areas(frame.area());

    let autostart = if app.autostart { "on" } else { "off" };
    let game = app.status.game.iter().map(|g| format!(" Playing {g} "));
    let block = Block::bordered()
        .border_style(Style::new().dim())
        .title(" Padguin ".bold())
        .title(Line::from(game.collect::<String>()).right_aligned())
        .title_bottom(format!(" vibration {} ", app.status.vibration))
        .title_bottom(emulators(app.status.emulators))
        .title_bottom(Line::from(format!(" autostart {autostart} ")).right_aligned())
        .padding(Padding::uniform(1));
    match &app.settings {
        Some(open) => settings::draw(frame, body, block, open, app.around()),
        None => frame.render_widget(players(app).block(block), body),
    }
    frame.render_widget(announcement(app), message);
    frame.render_widget(Paragraph::new(hints), keys);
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
    if let Some(presses) = presses(player) {
        title.push(format!("   {presses}").cyan());
    }
    if is_selected {
        title[1] = title[1].clone().cyan();
    }
    let controllers = player.controllers.iter().map(controller);
    std::iter::once(title.into()).chain(controllers).collect()
}

/// What a player holds and what games see of it, such as `B → Cross`.
fn presses(player: &Player) -> Option<String> {
    let (held, seen) = (player.input.buttons, player.output.buttons);
    let held = held.names().join(" + ");
    let seen = player.mode.names_of(seen).join(" + ");
    let seen = if seen.is_empty() { "nothing" } else { &seen };
    (!held.is_empty()).then(|| format!("{held} → {seen}"))
}

fn controller<'a>(controller: &Controller) -> Line<'a> {
    let mut line = vec![Span::from(format!("    {:<18}", controller.model.label()))];
    if let Some(power) = controller.power {
        line.extend(battery(power));
    }
    if let Some(hz) = controller.hz {
        line.push(format!("  {hz} Hz").dim());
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

/// What the user is writing, and below it what went wrong with that. The help could
/// take the room of the second line.
fn announcement(app: &App) -> Paragraph<'_> {
    let open = app.settings.as_ref();
    let typed = open.and_then(|open| settings::typed(open, app.around(), app.message.is_none()));
    let message = match &app.message {
        Some(Message::Info(text)) => Some(Line::from(text.as_str())),
        Some(Message::Error(text)) => Some(Line::from(text.as_str()).red()),
        Some(Message::Question(text, _)) => Some(Line::from(format!("{text} (y/n)")).yellow()),
        None if app.joining.is_some() => {
            Some(Line::from("Choose the other Joy-Con and press j. Esc cancels.").yellow())
        }
        None => None,
    };
    let lines: Vec<Line> = typed.into_iter().chain(message).collect();
    Paragraph::new(lines).wrap(Wrap { trim: true })
}

#[cfg(test)]
#[path = "../../tests/screen/view.rs"]
mod tests;
