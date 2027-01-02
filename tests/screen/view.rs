use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::config::Choices;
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
                       input 4196356 0 0 0 0\n\
                       output 4194308 0 0 0 0\n\
                       player 2 xbox single\n\
                       controller pro paired unknown\n\
                       pace 133");
    app.press(KeyCode::Char('x'));
    let expected = "
 ┌ Padguin ──────────────────── Playing Fall Guys with its own settings ┐
 │                                                                      │
 │ ▸ Player 1  PS5 gamepad   B + LStick + L → Cross + L1                │
 │     Joy-Con 2 (L)     ━━━━━━━━━ 100%                                 │
 │     Joy-Con 2 (R)     ━━━━━━━━━ 11%, charging  not paired            │
 │                                                                      │
 │   Player 2  Xbox 360 gamepad                                         │
 │     Pro Controller 2    133 Hz                                       │
 │                                                                      │
 └ vibration 80% ─ emulators on ────────────────────────── autostart on ┘
 Every controller will disconnect. Stop Padguin? (y/n)

 ↑↓ choose   < > reorder   m gamepad   M all   j join   J all   s split
 S all   p pair   f find   d disconnect   ←→ vibration   e emulators
 a autostart   c settings   x stop   q close";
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

/// The settings after these keys, with this in the file.
fn settings(file: &str, keys: &[KeyCode], height: u16) -> String {
    settings_in(file, keys, 74, height)
}

fn settings_in(file: &str, keys: &[KeyCode], width: u16, height: u16) -> String {
    let mut app = app("mode xbox\ngrip separate\nemulators blocked 26760\ngame Hades");
    app.press(KeyCode::Char('c'));
    let show = |app: &mut App| {
        let open = app.settings.as_mut().unwrap();
        let game = open.game().map(str::to_string);
        open.refresh(Choices::parse(file, game.as_deref()).unwrap());
    };
    show(&mut app);
    for key in keys {
        app.press(*key);
        show(&mut app);
    }
    drawn(&app, width, height)
}

#[test]
fn shows_every_setting() {
    let file = "vibration = 80\nmouse.gyro = 'ZL'\nbuttons.GR = 'none'";
    let text = settings(file, &[KeyCode::Down; 8], 42);
    for line in [
        "   Settings for                       Every game",
        "   Vibration                          80%",
        "   On an Xbox gamepad, A is A         off",
        "   Turning moves the pointer          while holding ZL",
        " ▸ Port for emulators                 26760, in use by something else",
        "   Gamepad for everyone               Xbox 360",
        "   Joy-Con                            stay separate",
        "   Start when you log in              on",
        "Buttons",
        "   Y                                  itself",
    ] {
        assert!(text.contains(line), "{line:?} is not in\n{text}");
    }
}

#[test]
fn shows_what_a_game_changes() {
    let file = "vibration = 80\nbuttons.GR = 'none'\n[games.Hades]\nmouse.table = false";
    let text = settings(file, &[KeyCode::Right, KeyCode::Down], 20);
    for line in [
        "   Settings for                       Hades",
        " ▸ Gamepad                            the one of each player",
        "   Vibration                          80%  as always",
        "   A Joy-Con on a table is a mouse    off",
    ] {
        assert!(text.contains(line), "{line:?} is not in\n{text}");
    }
    assert!(!text.contains("log in"));
}

#[test]
fn follows_the_chosen_setting_down_the_list() {
    let mut keys = vec![KeyCode::PageDown; 9];
    let text = settings("", &keys, 16);
    assert!(text.contains(" ▸ ZL"), "{text}");
    keys.push(KeyCode::Enter);
    keys.extend("turbo".chars().map(KeyCode::Char));
    keys.push(KeyCode::Enter);
    // Also where the help would leave no room for it.
    for width in [74, 50] {
        let text = settings_in("", &keys, width, 18);
        assert!(text.contains("ZL: turbo█"), "{text}");
        assert!(text.contains("no button called `turbo`"), "{text}");
    }
}
