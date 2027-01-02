//! How controllers behave right now.

use crate::cemuhook;
use crate::gamepad::Mode;
use crate::mouse;
use crate::percent::Percent;
use crate::remap::Remap;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Profile {
    /// What is being played, if anything.
    pub game: Option<Game>,
    /// The gamepad that the game needs, whatever the player chose before.
    pub mode: Option<Mode>,
    pub vibration: Percent,
    pub buttons: Remap,
    /// Whether the buttons of an Xbox gamepad go by their letters instead of their places.
    pub xbox_letters: bool,
    pub mouse: mouse::Settings,
    /// The same for every game.
    pub cemuhook: cemuhook::Settings,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    pub label: String,
    /// What the user calls it in the configuration, if it is there.
    pub key: Option<String>,
}
