//! The file where the user says how controllers should behave.

mod change;
mod choices;
mod file;
mod watch;

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer};

use crate::cemuhook;
use crate::gamepad::Mode;
use crate::games::Program;
use crate::mouse;
use crate::named::Named;
use crate::percent::Percent;
use crate::profile::{Game, Profile};
use crate::remap::Remap;

pub use change::Change;
pub use choices::Choices;
pub use file::{change, create, path, set_vibration};
pub use watch::watch;

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    vibration: Percent,
    buttons: Remap,
    mouse: mouse::Changes,
    cemuhook: cemuhook::Settings,
    games: BTreeMap<String, Rules>,
}

/// What changes while a game is running.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Rules {
    #[serde(deserialize_with = "mode")]
    mode: Option<Mode>,
    vibration: Option<Percent>,
    buttons: Remap,
    mouse: mouse::Changes,
}

impl Config {
    /// The error is one line, and says where the mistake is.
    fn parse(text: &str) -> Result<Self, String> {
        toml_edit::de::from_str(text).map_err(|e| {
            let message = e.message().replace('\n', " ");
            match e.span() {
                Some(span) => {
                    let before = text.get(..span.start).unwrap_or(text);
                    let line = before.matches('\n').count() + 1;
                    format!("config.toml, line {line}: {message}")
                }
                None => format!("config.toml: {message}"),
            }
        })
    }

    /// Decides how controllers behave with these programs running.
    fn profile(&self, running: &[Program]) -> Profile {
        let chosen = running.iter().find_map(|program| {
            let mut games = self.games.iter();
            let (key, rules) = games.find(|(key, _)| program.is_called(key))?;
            Some((program, key, rules))
        });
        let mouse = mouse::Settings::default().with(&self.mouse);
        let Some((program, key, rules)) = chosen else {
            let game = running.iter().find(|p| p.is_game);
            return Profile {
                game: game.map(|p| Game {
                    label: p.label.clone(),
                    key: None,
                }),
                mode: None,
                vibration: self.vibration,
                buttons: self.buttons.clone(),
                mouse,
                cemuhook: self.cemuhook,
            };
        };
        Profile {
            game: Some(Game {
                label: program.label.clone(),
                key: Some(key.clone()),
            }),
            mode: rules.mode,
            vibration: rules.vibration.unwrap_or(self.vibration),
            buttons: self.buttons.with(&rules.buttons),
            mouse: mouse.with(&rules.mouse),
            cemuhook: self.cemuhook,
        }
    }
}

fn mode<'de, D: Deserializer<'de>>(value: D) -> Result<Option<Mode>, D::Error> {
    let name = String::deserialize(value)?;
    let names = || Mode::VALUES.iter().map(|(_, name)| *name);
    let unknown = || {
        let names: Vec<_> = names().collect();
        serde::de::Error::custom(format!("`{name}` is not one of {}", names.join(", ")))
    };
    Mode::parse(&name).map(Some).ok_or_else(unknown)
}

#[cfg(test)]
#[path = "../tests/config.rs"]
mod tests;
