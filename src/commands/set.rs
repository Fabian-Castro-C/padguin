//! `padguin set`: show and change what the configuration file says.

use super::Result;
use crate::config::{self, Change, Choices, Key};

const GAME: &str = "--game";
/// Undoes a setting, or all of those of a game.
const DEFAULT: &str = "default";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Set<'a> {
    /// `None` is for every game.
    game: Option<&'a str>,
    wish: Wish<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wish<'a> {
    List,
    Show(&'a str),
    Change(&'a str, &'a str),
    ForgetGame,
}

impl<'a> Set<'a> {
    /// Understands `[--game GAME] [NAME [VALUE]]`.
    pub fn parse(args: &[&'a str]) -> Option<Self> {
        let (game, rest) = match args {
            [option, game, rest @ ..] if *option == GAME => (Some(*game), rest),
            _ => (None, args),
        };
        let wish = match *rest {
            [] => Wish::List,
            [name, ..] if name.starts_with('-') => return None,
            [DEFAULT] if game.is_some() => Wish::ForgetGame,
            [name] => Wish::Show(name),
            [name, value] => Wish::Change(name, value),
            _ => return None,
        };
        Some(Self { game, wish })
    }

    /// Works while Padguin is stopped too. A running one notices within a second.
    pub fn run(self) -> Result<()> {
        let read = || Choices::read(self.game);
        println!(
            "{}",
            match self.wish {
                Wish::List => list(&read()?, self.game.is_some()),
                Wish::Show(name) => {
                    let key = self.key(name)?;
                    text(key, &read()?)
                }
                Wish::Change(name, value) => {
                    let key = self.key(name)?;
                    self.change(&match value {
                        DEFAULT => Change::Forget(key),
                        _ => key.change(value)?,
                    })?;
                    let choices = read()?;
                    match key {
                        Key::Buttons | Key::TableButtons => list(&choices, self.game.is_some()),
                        _ => row(key, &choices, self.game.is_some()),
                    }
                }
                Wish::ForgetGame => {
                    self.change(&Change::ForgetGame)?;
                    list(&read()?, true)
                }
            }
        );
        Ok(())
    }

    fn change(self, change: &Change) -> Result<()> {
        Ok(config::change(&config::path()?, self.game, change)?)
    }

    fn key(self, name: &str) -> std::result::Result<Key, String> {
        let key = Key::parse(name).ok_or_else(|| {
            format!(
                "there is no setting called `{name}`. `padguin set` shows them, \
                 and every button has one too, such as `buttons.GL`"
            )
        })?;
        match self.game {
            Some(_) if key.is_shared() => Err(format!(
                "`{name}` is the same for every game. Leave out {GAME}"
            )),
            None if key == Key::Mode => Err(format!(
                "a gamepad in the settings is only for one game, with {GAME}. \
                 For everyone else, use `padguin mode`"
            )),
            _ => Ok(key),
        }
    }
}

/// What is there to change. Of the buttons, only those that do something else.
fn list(choices: &Choices, is_game: bool) -> String {
    let keys = config::keys(is_game).into_iter();
    let keys = keys.filter(|key| *key == Key::Mode || key.value(choices).is_some());
    let mut lines: Vec<String> = keys.map(|key| row(key, choices, is_game)).collect();
    if !is_game && !choices.games.is_empty() {
        let games = choices.games.join(", ");
        lines.push(format!("\nGames with their own settings: {games}"));
    }
    lines.join("\n")
}

fn row(key: Key, choices: &Choices, is_game: bool) -> String {
    let is_inherited = is_game && !choices.is_own(key) && key.value(choices).is_some();
    let note = if is_inherited { "as always" } else { "" };
    let row = format!("{:<22}{:<14}{note}", key.name(), text(key, choices));
    row.trim_end().to_string()
}

fn text(key: Key, choices: &Choices) -> String {
    key.value(choices).unwrap_or(DEFAULT.into())
}

#[cfg(test)]
#[path = "../../tests/commands/set.rs"]
mod tests;
