//! The view with every setting: what is chosen and what each key does.

mod rows;
pub mod view;

use ratatui::crossterm::event::KeyCode;

use super::app::{Action, Message};
use crate::config::{Change, Choices};
use crate::games::simplify;
use crate::grip::Grip;
use crate::named::Named;
use crate::request::Request;
use crate::status::Status;
use rows::{Item, Row};

/// How far the keys for pages go.
const PAGE: isize = 10;

/// What the settings need to know from the rest of the screen.
#[derive(Clone, Copy)]
pub struct Around<'a> {
    pub status: &'a Status,
    pub autostart: bool,
}

#[derive(Default)]
pub struct Settings {
    /// Whose settings these are. `None` is for every game.
    game: Option<String>,
    choices: Choices,
    selected: Item,
    /// What the user is writing as the new value.
    typing: Option<String>,
}

/// What a key leads to.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Stay,
    /// Back to the players.
    Leave,
    Act(Action),
    Say(Message),
}

impl Settings {
    pub fn game(&self) -> Option<&str> {
        self.game.as_deref()
    }

    /// Takes what the file says now.
    pub fn refresh(&mut self, choices: Choices) {
        self.choices = choices;
    }

    pub fn press(&mut self, key: KeyCode, around: Around) -> Outcome {
        if let Some(text) = self.typing.take() {
            return self.write(text, key, around);
        }
        match key {
            KeyCode::Esc => return Outcome::Leave,
            KeyCode::Char('q') => return Outcome::Act(Action::Quit),
            KeyCode::Up => self.go(-1, around),
            KeyCode::Down => self.go(1, around),
            KeyCode::PageUp => self.go(-PAGE, around),
            KeyCode::PageDown => self.go(PAGE, around),
            KeyCode::Left => return self.step(false, around),
            KeyCode::Right => return self.step(true, around),
            KeyCode::Backspace | KeyCode::Delete => return self.forget(),
            KeyCode::Enter => match self.selected {
                item if item.can_be_typed() => self.typing = Some(String::new()),
                Item::File => return Outcome::Act(Action::EditFile),
                _ => return self.step(true, around),
            },
            _ => {}
        }
        Outcome::Stay
    }

    fn rows(&self, around: Around) -> Vec<Row> {
        rows::rows(self.game(), &self.choices, around)
    }

    fn go(&mut self, by: isize, around: Around) {
        let rows = self.rows(around);
        let at = rows.iter().position(|row| row.item == self.selected);
        let last = rows.len().saturating_sub(1);
        let at = at.unwrap_or(0).saturating_add_signed(by).min(last);
        self.selected = rows.get(at).map_or(Item::default(), |row| row.item);
    }

    /// Changes the value to the one after it, or before it.
    fn step(&mut self, up: bool, around: Around) -> Outcome {
        let request = match self.selected {
            Item::Scope => {
                self.game = self.next_game(up, around.status);
                return Outcome::Stay;
            }
            Item::File => return Outcome::Stay,
            Item::Autostart => return Outcome::Act(Action::SetAutostart(!around.autostart)),
            Item::Key(key) => {
                let change = key.step(&self.choices, up);
                return change.map_or(Outcome::Stay, |change| self.change(change));
            }
            Item::Grip => match around.status.grip {
                Grip::Joined => Request::Split(None),
                Grip::Separate => Request::Join(None),
            },
            Item::Mode => {
                let mode = around.status.mode;
                Request::Mode(mode.beside(up), None)
            }
        };
        Outcome::Act(Action::Ask(request))
    }

    /// Goes back to what is usual.
    fn forget(&self) -> Outcome {
        match (self.selected, self.game()) {
            (Item::Key(key), _) if self.choices.is_own(key) => self.change(Change::Forget(key)),
            (Item::Scope, Some(game)) if !self.choices.own.is_empty() => {
                let question = format!("Forget every setting that {game} has of its own?");
                let action = Action::Change(self.game.clone(), Change::ForgetGame);
                Outcome::Say(Message::Question(question, action))
            }
            _ => Outcome::Stay,
        }
    }

    /// Handles a key while the user writes a value.
    fn write(&mut self, mut text: String, key: KeyCode, around: Around) -> Outcome {
        match key {
            KeyCode::Esc => return Outcome::Stay,
            KeyCode::Enter => {
                let result = self.take(text.trim(), around);
                return result.unwrap_or_else(|problem| {
                    self.typing = Some(text);
                    Outcome::Say(Message::Error(problem))
                });
            }
            KeyCode::Backspace => drop(text.pop()),
            KeyCode::Char(c) => text.push(c),
            _ => {}
        }
        self.typing = Some(text);
        Outcome::Stay
    }

    fn take(&mut self, text: &str, around: Around) -> Result<Outcome, String> {
        match self.selected {
            Item::Scope => {
                // However the file or the running game spells it.
                let known = self.games(around.status);
                let same = known.into_iter().find(|g| simplify(g) == simplify(text));
                self.game = same.or_else(|| (!text.is_empty()).then(|| text.to_string()));
                Ok(Outcome::Stay)
            }
            Item::Key(_) if text.is_empty() => Ok(self.forget()),
            Item::Key(key) => key.change(text).map(|change| self.change(change)),
            _ => Ok(Outcome::Stay),
        }
    }

    fn change(&self, change: Change) -> Outcome {
        Outcome::Act(Action::Change(self.game.clone(), change))
    }

    /// Those that may have settings.
    fn games(&self, status: &Status) -> Vec<String> {
        let mut games = self.choices.games.clone();
        let playing = status.game.as_ref();
        let playing = playing.map(|game| game.key.as_ref().unwrap_or(&game.label));
        for more in playing.into_iter().chain(&self.game) {
            if !games.contains(more) {
                games.push(more.clone());
            }
        }
        games
    }

    fn next_game(&self, up: bool, status: &Status) -> Option<String> {
        let games = self.games(status).into_iter().map(Some);
        let all: Vec<_> = [None].into_iter().chain(games).collect();
        let at = all.iter().position(|game| *game == self.game).unwrap_or(0);
        let by = if up { 1 } else { all.len() - 1 };
        all[(at + by) % all.len()].clone()
    }
}

#[cfg(test)]
#[path = "../../tests/screen/settings.rs"]
mod tests;
