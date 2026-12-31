//! What the screen shows and what each key does. Draws nothing.

use std::io;

use ratatui::crossterm::event::KeyCode;

use super::settings::{Around, Outcome, Settings};
use crate::config::Change;
use crate::named::Named;
use crate::percent::Percent;
use crate::protocol::advertisement::Model;
use crate::request::Request;
use crate::status::{Emulators, Player, Status};

/// Something to do outside of the screen.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Quit,
    Stop,
    SetAutostart(bool),
    Ask(Request),
    /// Changes the file, for every game or for one.
    Change(Option<String>, Change),
    EditFile,
}

#[derive(Debug, PartialEq)]
pub enum Message {
    Info(String),
    Error(String),
    /// Waits for a yes before doing something.
    Question(String, Action),
}

pub struct App {
    pub status: Status,
    /// The number of the player that keys apply to.
    pub selected: usize,
    /// A Joy-Con that waits for another one to join.
    pub joining: Option<usize>,
    pub message: Option<Message>,
    pub autostart: bool,
    /// Open instead of the players.
    pub settings: Option<Settings>,
}

const PAIR: &str = "It will stop waking your console until you pair it there again. Pair?";
const STOP: &str = "Every controller will disconnect. Stop Padguin?";

/// In percent.
const VIBRATION_STEP: u8 = 10;

impl App {
    pub fn new(autostart: bool) -> Self {
        Self {
            status: Status::default(),
            selected: 1,
            joining: None,
            message: None,
            autostart,
            settings: None,
        }
    }

    /// Takes the latest status, or why there is none.
    pub fn refresh(&mut self, status: io::Result<Status>) {
        self.status = status.unwrap_or_else(|e| Status {
            problems: vec![e.to_string()],
            ..Status::default()
        });
        let numbers = || self.status.players.iter().map(|p| p.number);
        if !numbers().any(|n| n == self.selected) {
            let before = numbers().take_while(|&n| n < self.selected).last();
            self.selected = before.or_else(|| numbers().next()).unwrap_or(1);
        }
        if self.joining.is_some_and(|j| !numbers().any(|n| n == j)) {
            self.joining = None;
        }
    }

    pub fn complain(&mut self, error: &impl ToString) {
        self.message = Some(Message::Error(error.to_string()));
    }

    pub fn press(&mut self, key: KeyCode) -> Option<Action> {
        if let Some(Message::Question(_, action)) = self.message.take() {
            return matches!(key, KeyCode::Char('y' | 'Y')).then_some(action);
        }
        if self.settings.is_some() {
            return self.set(key);
        }
        match key {
            KeyCode::Char('q') => return Some(Action::Quit),
            KeyCode::Char('a') => return Some(Action::SetAutostart(!self.autostart)),
            KeyCode::Char('c') => self.settings = Some(Settings::default()),
            KeyCode::Char('x') => {
                self.message = Some(Message::Question(STOP.into(), Action::Stop));
            }
            KeyCode::Left | KeyCode::Right => {
                let up = key == KeyCode::Right;
                let level = self.status.vibration.step(up, VIBRATION_STEP);
                return Some(Action::Ask(Request::Vibration(level)));
            }
            KeyCode::Char('S') => return Some(Action::Ask(Request::Split(None))),
            KeyCode::Char('J') => return Some(Action::Ask(Request::Join(None))),
            KeyCode::Char('e') => {
                let on = self.status.emulators == Emulators::Off;
                return Some(Action::Ask(Request::Cemuhook(on)));
            }
            KeyCode::Up => self.step(-1),
            KeyCode::Down => self.step(1),
            KeyCode::Esc if self.joining.is_some() => self.joining = None,
            KeyCode::Esc => return Some(Action::Quit),
            _ => {
                let player = self.player(self.selected)?.clone();
                return self.change(key, &player);
            }
        }
        None
    }

    /// Handles the keys of the settings.
    fn set(&mut self, key: KeyCode) -> Option<Action> {
        let around = Around {
            status: &self.status,
            autostart: self.autostart,
        };
        match self.settings.as_mut()?.press(key, around) {
            Outcome::Stay => {}
            Outcome::Leave => self.settings = None,
            Outcome::Act(action) => return Some(action),
            Outcome::Say(message) => self.message = Some(message),
        }
        None
    }

    pub fn around(&self) -> Around<'_> {
        Around {
            status: &self.status,
            autostart: self.autostart,
        }
    }

    /// Handles the keys that change a player.
    fn change(&mut self, key: KeyCode, player: &Player) -> Option<Action> {
        let number = player.number;
        let request = match key {
            KeyCode::Char('m') => Request::Mode(player.mode.beside(true), Some(number)),
            KeyCode::Char('M') => Request::Mode(player.mode.beside(true), None),
            KeyCode::Char('s') => Request::Split(Some(number)),
            KeyCode::Char('f') => Request::Find(number, Percent::FULL),
            KeyCode::Char('d') => Request::Disconnect(number),
            KeyCode::Char('j') => return self.join(player),
            KeyCode::Char('<') => return self.renumber(number, -1),
            KeyCode::Char('>') => return self.renumber(number, 1),
            KeyCode::Char('p') if player.controllers.iter().all(|c| c.paired) => {
                self.message = Some(Message::Info("It is already paired.".into()));
                return None;
            }
            KeyCode::Char('p') => {
                let pair = Action::Ask(Request::Pair(Some(number)));
                self.message = Some(Message::Question(PAIR.into(), pair));
                return None;
            }
            _ => return None,
        };
        Some(Action::Ask(request))
    }

    /// Joins the player with the only Joy-Con that fits, or lets the user choose.
    fn join(&mut self, player: &Player) -> Option<Action> {
        let number = player.number;
        if let Some(first) = self.joining.take().filter(|&first| first != number) {
            return Some(Action::Ask(Request::Join(Some((first, number)))));
        }
        let fits = |p: &&Player| match (lone_joycon(player), lone_joycon(p)) {
            (Some(a), Some(b)) => a != b,
            _ => false,
        };
        let others: Vec<usize> = self
            .status
            .players
            .iter()
            .filter(fits)
            .map(|p| p.number)
            .collect();
        match others[..] {
            [] => {
                let help = "Joining needs a separate left and right Joy-Con.";
                self.message = Some(Message::Info(help.into()));
                None
            }
            [other] => Some(Action::Ask(Request::Join(Some((number, other))))),
            _ => {
                self.joining = Some(number);
                None
            }
        }
    }

    /// Moves the selected player up or down in the list. The selection goes along.
    fn renumber(&mut self, player: usize, by: isize) -> Option<Action> {
        let number = self.neighbor(by)?;
        self.selected = number;
        Some(Action::Ask(Request::Move(player, number)))
    }

    fn step(&mut self, by: isize) {
        self.selected = self.neighbor(by).unwrap_or(self.selected);
    }

    /// The number of the player this far below the selected one.
    fn neighbor(&self, by: isize) -> Option<usize> {
        let numbers: Vec<usize> = self.status.players.iter().map(|p| p.number).collect();
        let at = numbers.iter().position(|&n| n == self.selected)?;
        numbers.get(at.checked_add_signed(by)?).copied()
    }

    fn player(&self, number: usize) -> Option<&Player> {
        self.status.players.iter().find(|p| p.number == number)
    }
}

fn lone_joycon(player: &Player) -> Option<Model> {
    match player.controllers[..] {
        [c] if !player.joined && c.model.is_joycon() => Some(c.model),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../tests/screen/app.rs"]
mod tests;
