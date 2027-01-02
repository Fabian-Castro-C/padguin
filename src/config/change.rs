//! One change to the file, for every game or for one.

use toml_edit::{DocumentMut, Item, TableLike, Value};

use super::document::{assign, existing, put, table};
use super::erase::erase;
use super::{Config, Key};
use crate::cemuhook::Port;
use crate::gamepad::Mode;
use crate::games::simplify;
use crate::mouse::Gyro;
use crate::named::Named;
use crate::percent::Percent;
use crate::protocol::buttons::Buttons;

const GAMES: &str = "games";

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    /// Only for a game.
    Mode(Mode),
    Vibration(Percent),
    /// Whether A is A on an Xbox gamepad, and not what is in its place.
    XboxLetters(bool),
    /// Makes a button act like others, by name.
    Button(Buttons, String),
    Table(bool),
    TableSpeed(f32),
    /// The same as [`Change::Button`] while its Joy-Con slides on a table.
    TableButton(Buttons, String),
    /// When turning a controller moves the pointer.
    Gyro(Gyro),
    GyroSpeed(f32),
    /// Whether emulators can read what players do. Always for every game.
    Cemuhook(bool),
    CemuhookPort(Port),
    /// Goes back to what it is for every game, or to what it is without the file.
    Forget(Key),
    /// Everything that a game has of its own.
    ForgetGame,
}

impl Change {
    /// Returns the file with the change, or why there cannot be one. Everything else
    /// stays as the user wrote it.
    pub fn apply(&self, text: &str, game: Option<&str>) -> Result<String, String> {
        let mut document: DocumentMut = text
            .parse()
            .map_err(|_| "config.toml has a mistake. Fix it first")?;
        let game = game.filter(|_| !self.key().is_some_and(Key::is_shared));
        let game = game.map(|game| called(&document, game).unwrap_or(game.to_string()));
        let text = match self.erased(text, game.as_deref()) {
            Some(text) => text,
            None => {
                self.write(document.as_table_mut(), game.as_deref())?;
                document.to_string()
            }
        };
        Config::parse(&text).map(|_| text)
    }

    /// The file without the lines of what this forgets, if that is all it takes.
    fn erased(&self, text: &str, game: Option<&str>) -> Option<String> {
        let Self::Forget(key) = self else { return None };
        let name = key.name();
        let games = game.into_iter().flat_map(|game| [GAMES, game]);
        let mut path: Vec<_> = games.chain(name.split('.')).collect();
        match key {
            Key::Buttons | Key::TableButtons => erase(text, &path, |_| true),
            Key::Button(button) | Key::TableButton(button) => {
                path.pop();
                erase(text, &path, |name| Buttons::parse(name) == Some(*button))
            }
            _ => {
                let own = path.pop()?;
                erase(text, &path, |name| name == own)
            }
        }
    }

    /// The setting that it changes, unless it is all of them.
    fn key(&self) -> Option<Key> {
        Some(match self {
            Self::Mode(_) => Key::Mode,
            Self::Vibration(_) => Key::Vibration,
            Self::XboxLetters(_) => Key::XboxLetters,
            Self::Button(button, _) => Key::Button(*button),
            Self::Table(_) => Key::Table,
            Self::TableSpeed(_) => Key::TableSpeed,
            Self::TableButton(button, _) => Key::TableButton(*button),
            Self::Gyro(_) => Key::Gyro,
            Self::GyroSpeed(_) => Key::GyroSpeed,
            Self::Cemuhook(_) => Key::Cemuhook,
            Self::CemuhookPort(_) => Key::CemuhookPort,
            Self::Forget(key) => *key,
            Self::ForgetGame => return None,
        })
    }

    /// What the file says, or `None` to say nothing.
    fn value(&self) -> Option<Value> {
        // More decimals would only show how computers store numbers.
        let short = |speed: f32| (f64::from(speed) * 100.0).round() / 100.0;
        Some(match self {
            Self::Mode(mode) => mode.name().into(),
            Self::Vibration(level) => i64::from(level.get()).into(),
            Self::Button(_, target) | Self::TableButton(_, target) => target.into(),
            Self::XboxLetters(on) | Self::Table(on) | Self::Cemuhook(on) => (*on).into(),
            Self::TableSpeed(speed) | Self::GyroSpeed(speed) => short(*speed).into(),
            Self::Gyro(when) => when.to_string().into(),
            Self::CemuhookPort(port) => i64::from(port.get()).into(),
            Self::Forget(_) | Self::ForgetGame => return None,
        })
    }

    fn write(&self, root: &mut dyn TableLike, game: Option<&str>) -> Result<(), String> {
        let games = game.map(|game| [GAMES, game]);
        let rules = games.as_ref().map_or(&[][..], |path| &path[..]);
        let Some(key) = self.key() else {
            let game = game.ok_or("only a game can be forgotten")?;
            if let Some(games) = existing(root, &[GAMES]) {
                games.remove(game);
            }
            return Ok(());
        };
        let name = key.name();
        let mut path = [rules, &name.split('.').collect::<Vec<_>>()].concat();
        let own = path.pop().unwrap_or_default();
        let value = self.value();
        let table = match value {
            Some(_) => table(root, &path)?,
            None => match existing(root, &path) {
                Some(table) => table,
                None => return Ok(()),
            },
        };
        match (key, value) {
            (Key::Button(button) | Key::TableButton(button), value) => {
                assign(table, button, value.as_ref().and_then(Value::as_str));
            }
            (Key::Buttons | Key::TableButtons, _) => {
                let buttons = table.get_mut(own).and_then(Item::as_table_like_mut);
                buttons.into_iter().for_each(|b| b.clear());
            }
            (_, Some(value)) => put(table, own, value),
            (_, None) => drop(table.remove(own)),
        }
        Ok(())
    }
}

/// How the user spelled the name of a game in the file.
fn called(document: &DocumentMut, game: &str) -> Option<String> {
    let games = document.get(GAMES)?.as_table_like()?;
    let mut keys = games.iter().map(|(key, _)| key.to_string());
    keys.find(|key| simplify(key) == simplify(game))
}

#[cfg(test)]
#[path = "../../tests/config/change.rs"]
mod tests;
