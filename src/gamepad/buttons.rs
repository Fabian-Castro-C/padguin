//! Which buttons each gamepad has, and what games call them.
//!
//! A place has the name of the button that a controller has there, so the lowest one
//! is B on every gamepad.

use super::{Mode, xbox};
use crate::protocol::buttons::Buttons;

type Names = &'static [(Buttons, &'static str)];

const DIRECTIONS: Names = &[
    (Buttons::UP, "Up"),
    (Buttons::DOWN, "Down"),
    (Buttons::LEFT, "Left"),
    (Buttons::RIGHT, "Right"),
];
const PLAYSTATION: Names = &[
    (Buttons::B, "Cross"),
    (Buttons::A, "Circle"),
    (Buttons::Y, "Square"),
    (Buttons::X, "Triangle"),
    (Buttons::L, "L1"),
    (Buttons::R, "R1"),
    (Buttons::ZL, "L2"),
    (Buttons::ZR, "R2"),
    (Buttons::LEFT_STICK, "L3"),
    (Buttons::RIGHT_STICK, "R3"),
    (Buttons::PLUS, "Options"),
    (Buttons::HOME, "PS"),
    (Buttons::CAPTURE, "Touchpad"),
];
const PS5: Names = &[(Buttons::MINUS, "Create"), (Buttons::C, "Mute")];
const PS4: Names = &[(Buttons::MINUS, "Share")];
const XBOX: Names = &[
    (Buttons::B, "A"),
    (Buttons::A, "B"),
    (Buttons::Y, "X"),
    (Buttons::X, "Y"),
    (Buttons::L, "LB"),
    (Buttons::R, "RB"),
    (Buttons::ZL, "LT"),
    (Buttons::ZR, "RT"),
    (Buttons::LEFT_STICK, "LS"),
    (Buttons::RIGHT_STICK, "RS"),
    (Buttons::HOME, "Xbox"),
];
const XBOX_360: Names = &[(Buttons::MINUS, "Back"), (Buttons::PLUS, "Start")];
const XBOX_ONE: Names = &[(Buttons::MINUS, "View"), (Buttons::PLUS, "Menu")];
const SWITCH: Names = &[
    (Buttons::A, "A"),
    (Buttons::B, "B"),
    (Buttons::X, "X"),
    (Buttons::Y, "Y"),
    (Buttons::L, "L"),
    (Buttons::R, "R"),
    (Buttons::ZL, "ZL"),
    (Buttons::ZR, "ZR"),
    (Buttons::LEFT_STICK, "L3"),
    (Buttons::RIGHT_STICK, "R3"),
    (Buttons::MINUS, "Minus"),
    (Buttons::PLUS, "Plus"),
    (Buttons::HOME, "Home"),
    (Buttons::CAPTURE, "Capture"),
];
const SWITCH_2: Names = &[(Buttons::GL, "GL"), (Buttons::GR, "GR"), (Buttons::C, "C")];

impl Mode {
    fn names(self) -> impl Iterator<Item = &'static (Buttons, &'static str)> {
        let (family, own) = match self {
            Self::Ps5 | Self::Ps5Haptics => (PLAYSTATION, PS5),
            Self::Ps4 => (PLAYSTATION, PS4),
            Self::Xbox360 => (XBOX, XBOX_360),
            Self::XboxOne => (XBOX, XBOX_ONE),
            Self::Switch => (SWITCH, &[][..]),
            Self::Switch2 => (SWITCH, SWITCH_2),
        };
        DIRECTIONS.iter().chain(family).chain(own)
    }

    /// The places that games see pressed when a player holds these buttons.
    pub fn pressed(self, held: Buttons, xbox_letters: bool) -> Buttons {
        let held = match self {
            Self::Xbox360 | Self::XboxOne if xbox_letters => xbox::by_letter(held),
            _ => held,
        };
        let places = self.names().map(|(place, _)| *place);
        let pressed = places.filter(|place| held.contains(*place));
        pressed.fold(Buttons::default(), |all, place| all | place)
    }

    /// What games call the buttons in these places.
    pub fn names_of(self, places: Buttons) -> Vec<&'static str> {
        let names = self.names().filter(|(place, _)| places.contains(*place));
        names.map(|(_, name)| *name).collect()
    }
}

#[cfg(test)]
#[path = "../../tests/gamepad/buttons.rs"]
mod tests;
