//! What the file says, for a program that shows it.

use super::{Config, file};
use crate::cemuhook;
use crate::gamepad::Mode;
use crate::games::simplify;
use crate::mouse;
use crate::percent::Percent;
use crate::protocol::buttons::Buttons;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Choices {
    /// Those with their own settings.
    pub games: Vec<String>,
    /// The gamepad that the game needs, if it is not the usual one.
    pub mode: Option<Mode>,
    pub vibration: Percent,
    pub mouse: mouse::Settings,
    /// What some buttons do instead of their own job. For a game, only what it adds.
    pub buttons: Vec<(Buttons, String)>,
    /// The same for every game.
    pub cemuhook: cemuhook::Settings,
}

impl Choices {
    /// Reads those for every game, or those for one.
    pub fn read(game: Option<&str>) -> Result<Self, String> {
        let text = file::path().and_then(|path| file::read(&path));
        Self::parse(&text.map_err(|e| e.to_string())?, game)
    }

    fn parse(text: &str, game: Option<&str>) -> Result<Self, String> {
        let config = Config::parse(text)?;
        let same = |key: &&String| Some(simplify(key)) == game.map(simplify);
        let rules = config.games.keys().find(same).map(|key| &config.games[key]);
        let mouse = mouse::Settings::default().with(&config.mouse);
        Ok(Self {
            games: config.games.keys().cloned().collect(),
            mode: rules.and_then(|r| r.mode),
            vibration: rules.and_then(|r| r.vibration).unwrap_or(config.vibration),
            mouse: rules.map_or(mouse.clone(), |r| mouse.with(&r.mouse)),
            buttons: match game {
                Some(_) => rules.map(|r| r.buttons.entries()).unwrap_or_default(),
                None => config.buttons.entries(),
            },
            cemuhook: config.cemuhook,
        })
    }
}

#[cfg(test)]
#[path = "../../tests/config/choices.rs"]
mod tests;
