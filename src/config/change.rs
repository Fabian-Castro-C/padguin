//! One change to the file, for every game or for one.

use toml_edit::{DocumentMut, Item, Table, TableLike, Value, value};

use super::Config;
use crate::cemuhook::Port;
use crate::gamepad::Mode;
use crate::games::simplify;
use crate::named::Named;
use crate::percent::Percent;
use crate::protocol::buttons::Buttons;

const VIBRATION: &str = "vibration";
const MODE: &str = "mode";
const BUTTONS: &str = "buttons";
const MOUSE: &str = "mouse";
const CEMUHOOK: &str = "cemuhook";
const GAMES: &str = "games";

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    /// Only for a game. `None` uses the same gamepad as always.
    Mode(Option<Mode>),
    Vibration(Percent),
    /// Makes a button act like others, by name. `None` gives it back its own job.
    Button(Buttons, Option<String>),
    ForgetButtons,
    Table(bool),
    TableSpeed(f32),
    /// When turning a controller moves the pointer: "off", "always" or a button.
    Gyro(String),
    GyroSpeed(f32),
    /// Whether emulators can read what players do. Always for every game.
    Cemuhook(bool),
    CemuhookPort(Port),
}

impl Change {
    /// Returns the file with the change, or why there cannot be one. Everything else
    /// stays as the user wrote it.
    pub fn apply(&self, text: &str, game: Option<&str>) -> Result<String, String> {
        let mut document: DocumentMut = text
            .parse()
            .map_err(|_| "config.toml has a mistake. Fix it first")?;
        let is_shared = matches!(self, Self::Cemuhook(_) | Self::CemuhookPort(_));
        let rules: &mut dyn TableLike = match game.filter(|_| !is_shared) {
            Some(game) => {
                let games = table(document.as_table_mut(), GAMES, true)?;
                let key = games.iter().map(|(key, _)| key.to_string());
                let same = |key: &String| simplify(key) == simplify(game);
                let key = key.into_iter().find(same).unwrap_or(game.to_string());
                table(games, &key, false)?
            }
            None => document.as_table_mut(),
        };
        self.write(rules)?;
        let text = document.to_string();
        Config::parse(&text).map(|_| text)
    }

    fn write(&self, rules: &mut dyn TableLike) -> Result<(), String> {
        // More decimals would only show how computers store numbers.
        let short = |speed: f32| (f64::from(speed) * 100.0).round() / 100.0;
        match self {
            Self::Mode(Some(mode)) => put(rules, MODE, mode.name()),
            Self::Mode(None) => drop(rules.remove(MODE)),
            Self::Vibration(level) => put(rules, VIBRATION, i64::from(level.get())),
            Self::Button(button, target) => {
                let buttons = table(rules, BUTTONS, false)?;
                let names = buttons.iter().map(|(name, _)| name.to_string());
                let is_it = |name: &String| Buttons::parse(name) == Some(*button);
                let mut names = names.filter(is_it).collect::<Vec<_>>().into_iter();
                if let Some(target) = target {
                    let own = button.names().join("+");
                    put(buttons, &names.next().unwrap_or(own), target.as_str());
                }
                names.for_each(|name| drop(buttons.remove(&name)));
            }
            Self::ForgetButtons => drop(rules.get_mut(BUTTONS).map(|buttons| {
                if let Some(buttons) = buttons.as_table_like_mut() {
                    buttons.clear();
                }
            })),
            Self::Table(on) => put(table(rules, MOUSE, false)?, "table", *on),
            Self::TableSpeed(speed) => {
                put(table(rules, MOUSE, false)?, "table_speed", short(*speed))
            }
            Self::Gyro(when) => put(table(rules, MOUSE, false)?, "gyro", when.as_str()),
            Self::GyroSpeed(speed) => put(table(rules, MOUSE, false)?, "gyro_speed", short(*speed)),
            Self::Cemuhook(on) => put(table(rules, CEMUHOOK, false)?, "enabled", *on),
            Self::CemuhookPort(port) => put(
                table(rules, CEMUHOOK, false)?,
                "port",
                i64::from(port.get()),
            ),
        }
        Ok(())
    }
}

/// Finds a table or adds it. An implicit one has no header of its own.
fn table<'a>(
    parent: &'a mut dyn TableLike,
    key: &str,
    implicit: bool,
) -> Result<&'a mut dyn TableLike, String> {
    let item = parent.entry(key).or_insert_with(|| {
        let mut new = Table::new();
        new.set_implicit(implicit);
        Item::Table(new)
    });
    item.as_table_like_mut()
        .ok_or_else(|| format!("`{key}` is not a table in config.toml"))
}

/// Changes a value but not the comment after it.
fn put(table: &mut dyn TableLike, key: &str, new: impl Into<Value>) {
    let mut new = value(new);
    let old = table.get(key).and_then(Item::as_value);
    if let (Some(new), Some(old)) = (new.as_value_mut(), old) {
        *new.decor_mut() = old.decor().clone();
    }
    match table.get_mut(key) {
        Some(item) => *item = new,
        None => drop(table.insert(key, new)),
    }
}

#[cfg(test)]
#[path = "../../tests/config/change.rs"]
mod tests;
