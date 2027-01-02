//! What the file says, for a program that shows it.

use toml_edit::{DocumentMut, TableLike};

use super::document::names;
use super::{Config, Key, file};
use crate::cemuhook;
use crate::gamepad::Mode;
use crate::games::simplify;
use crate::mouse;
use crate::percent::Percent;
use crate::protocol::buttons::Buttons;
use crate::remap::Remap;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Choices {
    /// Those with their own settings.
    pub games: Vec<String>,
    /// The gamepad that the game needs, if it is not the usual one.
    pub mode: Option<Mode>,
    pub vibration: Percent,
    /// Whether the buttons of an Xbox gamepad go by their letters.
    pub xbox_letters: bool,
    pub mouse: mouse::Settings,
    /// What some buttons do instead of their own job. For a game, only what it adds.
    pub buttons: Vec<(Buttons, String)>,
    /// What buttons do in a game that does not say otherwise.
    pub usual_buttons: Vec<(Buttons, String)>,
    /// Both of them together.
    pub remap: Remap,
    /// The same for every game.
    pub cemuhook: cemuhook::Settings,
    /// What the user wrote for these games. The rest is as usual.
    pub own: Vec<Key>,
}

impl Choices {
    /// Reads those for every game, or those for one.
    pub fn read(game: Option<&str>) -> Result<Self, String> {
        let text = file::path().and_then(|path| file::read(&path));
        Self::parse(&text.map_err(|e| e.to_string())?, game)
    }

    pub fn parse(text: &str, game: Option<&str>) -> Result<Self, String> {
        let config = Config::parse(text)?;
        let same = |key: &&String| Some(simplify(key)) == game.map(simplify);
        let name = config.games.keys().find(same);
        let rules = name.map(|key| &config.games[key]);
        let mouse = mouse::Settings::default().with(&config.mouse);
        let usual_buttons = config.buttons.entries();
        Ok(Self {
            games: config.games.keys().cloned().collect(),
            mode: rules.and_then(|r| r.mode),
            vibration: rules.and_then(|r| r.vibration).unwrap_or(config.vibration),
            xbox_letters: rules
                .and_then(|r| r.xbox_letters)
                .unwrap_or(config.xbox_letters),
            mouse: rules.map_or(mouse.clone(), |r| mouse.with(&r.mouse)),
            buttons: match game {
                Some(_) => rules.map(|r| r.buttons.entries()).unwrap_or_default(),
                None => usual_buttons.clone(),
            },
            usual_buttons,
            remap: rules.map_or(config.buttons.clone(), |r| config.buttons.with(&r.buttons)),
            cemuhook: config.cemuhook,
            own: match (game, name) {
                (Some(_), None) => Vec::new(),
                (_, name) => own(text, name.map(String::as_str)),
            },
        })
    }

    pub fn is_own(&self, key: Key) -> bool {
        self.own.contains(&key)
    }
}

fn own(text: &str, game: Option<&str>) -> Vec<Key> {
    let Ok(document) = text.parse::<DocumentMut>() else {
        return Vec::new();
    };
    let rules: Option<&dyn TableLike> = match game {
        None => Some(document.as_table()),
        Some(game) => document
            .get("games")
            .and_then(|games| games.get(game)?.as_table_like()),
    };
    // Names of games have more dots, so they are no key.
    let names = rules.map(names).unwrap_or_default();
    names.iter().filter_map(|name| Key::parse(name)).collect()
}

#[cfg(test)]
#[path = "../../tests/config/choices.rs"]
mod tests;
