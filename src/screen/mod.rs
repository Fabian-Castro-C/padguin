//! The terminal screen: shows who is playing and changes how.
//!
//! It only talks to the running Padguin, so closing it disconnects nobody.

mod app;
mod hints;
mod settings;
mod view;

use std::io;
use std::time::Duration;

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::config::{self, Choices};
use crate::request::Request;
use crate::{commands, control, service};
use app::{Action, App};

/// Often enough to see what each button does as it is pressed.
const REFRESH_EVERY: Duration = Duration::from_millis(100);

/// Shows the screen until the user leaves.
pub fn run() -> io::Result<()> {
    let mut app = App::new(service::has_autostart());
    let mut terminal = ratatui::init();
    let result = drive(&mut terminal, &mut app);
    ratatui::restore();
    result
}

fn drive(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    loop {
        app.refresh(control::send(&Request::Status));
        if let Some(open) = &mut app.settings {
            match Choices::read(open.game()) {
                Ok(choices) => open.refresh(choices),
                Err(problem) if app.message.is_none() => app.complain(&problem),
                Err(_) => {}
            }
        }
        terminal.draw(|frame| view::draw(frame, app))?;
        if !event::poll(REFRESH_EVERY)? {
            continue;
        }
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }
        if is_interrupt(key) {
            return Ok(());
        }
        match app.press(key.code) {
            Some(Action::Quit) => return Ok(()),
            Some(Action::Stop) => match commands::service::halt() {
                Ok(()) => return Ok(()),
                Err(e) => app.complain(&e),
            },
            Some(Action::SetAutostart(on)) => match service::set_autostart(on) {
                Ok(()) => app.autostart = on,
                Err(e) => app.complain(&e),
            },
            Some(Action::Ask(request)) => {
                if let Err(e) = control::send(&request) {
                    app.complain(&e);
                }
            }
            Some(Action::Change(game, change)) => {
                let path = config::path();
                let result = path.and_then(|path| config::change(&path, game.as_deref(), &change));
                if let Err(e) = result {
                    app.complain(&e);
                }
            }
            Some(Action::EditFile) => {
                // The editor needs the terminal for itself.
                ratatui::restore();
                let result = commands::config::edit();
                *terminal = ratatui::init();
                match result {
                    Ok(true) => {}
                    Ok(false) => app.complain(&"set $EDITOR to open it from here"),
                    Err(e) => app.complain(&e),
                }
            }
            None => {}
        }
    }
}

fn is_interrupt(key: KeyEvent) -> bool {
    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL)
}
