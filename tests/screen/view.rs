use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::status::Status;

fn drawn(app: &App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| draw(frame, app)).unwrap();
    let text = terminal.backend().to_string().replace('\u{a0}', " ");
    let lines = text.lines().map(|l| l.trim_matches('"').trim_end());
    lines.collect::<Vec<_>>().join("\n")
}

fn app(status: &str) -> App {
    let mut app = App::new(true);
    app.refresh(Ok(Status::parse(status).unwrap()));
    app
}

#[test]
fn shows_players_and_batteries() {
    let mut app = app("vibration 80\n\
                       emulators ready 26760\n\
                       game Fall Guys\n\
                       rules fallguys\n\
                       player 1 ps5 joined\n\
                       controller left paired 9\n\
                       controller right guest 1+\n\
                       player 2 xbox single\n\
                       controller pro paired unknown");
    app.press(KeyCode::Char('x'));
    let expected = "
 ┌ sw2pad ───────────────────── Playing Fall Guys with its own settings ┐
 │                                                                      │
 │ ▸ Player 1  PS5 gamepad                                              │
 │     Joy-Con 2 (L)     ━━━━━━━━━ 100%                                 │
 │     Joy-Con 2 (R)     ━━━━━━━━━ 11%, charging  not paired            │
 │                                                                      │
 │   Player 2  Xbox 360 gamepad                                         │
 │     Pro Controller 2                                                 │
 │                                                                      │
 │                                                                      │
 └ vibration 80% ─ emulators on ────────────────────────── autostart on ┘
 Every controller will disconnect. Stop sw2pad? (y/n)

 ↑↓ choose   < > reorder   m gamepad   M for all   j join   s split
 p pair   ←→ vibration   e emulators   a autostart   x stop   q close";
    assert_eq!(drawn(&app, 74, 15), expected.trim_start_matches('\n'));
}

#[test]
fn helps_when_nobody_is_here() {
    let text = drawn(&app("problem no powered Bluetooth adapter found"), 74, 15);
    assert!(text.contains("no powered Bluetooth adapter found"));
    assert!(text.contains("hold Sync on a new one"));
}

#[test]
fn warns_when_the_port_for_emulators_is_taken() {
    let text = drawn(&app("emulators blocked 26760"), 74, 15);
    assert!(text.contains("emulators: port 26760 in use"), "{text}");
}

#[test]
fn narrow_terminals_show_every_key() {
    let text = drawn(&app(""), 40, 20);
    for key in ["x stop", "q close"] {
        assert!(text.contains(key), "{text}");
    }
}

#[test]
fn fits_anywhere() {
    let app = app("player 1 ps5 single\ncontroller pro paired 5");
    for (width, height) in [(1, 1), (10, 3), (200, 60)] {
        drawn(&app, width, height);
    }
}
