//! Everything the file can say, by name.

use super::Change;
use crate::gamepad::Mode;
use crate::mouse::{Gyro, Speed};
use crate::named::Named;
use crate::percent::Percent;
use crate::protocol::buttons::Buttons;
use crate::remap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Only for a game. Players choose theirs, which Padguin remembers elsewhere.
    Mode,
    Vibration,
    XboxLetters,
    Button(Buttons),
    /// All of them at once, only to forget them.
    Buttons,
    Table,
    TableSpeed,
    Gyro,
    GyroSpeed,
    /// What a button does while its Joy-Con slides on a table.
    TableButton(Buttons),
    TableButtons,
    Cemuhook,
    CemuhookPort,
}

const NAMES: [(Key, &str); 11] = [
    (Key::Mode, "mode"),
    (Key::Vibration, "vibration"),
    (Key::XboxLetters, "xbox_letters"),
    (Key::Buttons, "buttons"),
    (Key::Table, "mouse.table"),
    (Key::TableSpeed, "mouse.table_speed"),
    (Key::Gyro, "mouse.gyro"),
    (Key::GyroSpeed, "mouse.gyro_speed"),
    (Key::TableButtons, "mouse.buttons"),
    (Key::Cemuhook, "cemuhook.enabled"),
    (Key::CemuhookPort, "cemuhook.port"),
];

impl Key {
    /// The tables that it is in and its own name, with dots in between.
    pub fn name(self) -> String {
        let of =
            |all: Self, button: Buttons| format!("{}.{}", all.name(), button.names().join("+"));
        match self {
            Self::Button(button) => of(Self::Buttons, button),
            Self::TableButton(button) => of(Self::TableButtons, button),
            _ => {
                let named = NAMES.iter().find(|(key, _)| *key == self);
                named.map_or("", |(_, name)| name).to_string()
            }
        }
    }

    /// Understands buttons by any of their names.
    pub fn parse(name: &str) -> Option<Self> {
        if let Some((_, key)) = NAMES.iter().map(|(k, n)| (n, k)).find(|(n, _)| **n == name) {
            return Some(*key);
        }
        let (table, button) = name.rsplit_once('.')?;
        let button = Buttons::parse(button)?;
        match Self::parse(table)? {
            Self::Buttons => Some(Self::Button(button)),
            Self::TableButtons => Some(Self::TableButton(button)),
            _ => None,
        }
    }

    /// Whether games cannot have one of their own.
    pub fn is_shared(self) -> bool {
        matches!(self, Self::Cemuhook | Self::CemuhookPort)
    }

    /// The change that makes it say this, or why it cannot.
    pub fn change(self, text: &str) -> Result<Change, String> {
        let speed = || {
            let number = text.parse::<f64>().unwrap_or(f64::NAN);
            Speed::try_from(number)
                .map(Speed::get)
                .map_err(str::to_string)
        };
        Ok(match self {
            Self::Mode => Change::Mode(mode(text)?),
            Self::Vibration => {
                Change::Vibration(Percent::parse(text).ok_or("use a number from 0 to 100")?)
            }
            Self::XboxLetters => Change::XboxLetters(switch(text)?),
            Self::Button(button) => Change::Button(button, remap::target(text)?),
            Self::TableButton(button) => Change::TableButton(button, remap::target(text)?),
            Self::Buttons | Self::TableButtons => {
                return Err(format!("say which button, as in `{}.L`", self.name()));
            }
            Self::Table => Change::Table(switch(text)?),
            Self::TableSpeed => Change::TableSpeed(speed()?),
            Self::Gyro => Change::Gyro(Gyro::try_from(text.to_string())?),
            Self::GyroSpeed => Change::GyroSpeed(speed()?),
            Self::Cemuhook => Change::Cemuhook(switch(text)?),
            Self::CemuhookPort => Change::CemuhookPort(text.parse()?),
        })
    }
}

/// Finds a gamepad by name, or says which ones there are.
pub fn mode(name: &str) -> Result<Mode, String> {
    Mode::parse(name).ok_or_else(|| {
        let names: Vec<_> = Mode::VALUES.iter().map(|(_, name)| *name).collect();
        format!("`{name}` is not one of {}", names.join(", "))
    })
}

/// Commands say it like people, and the file like computers.
fn switch(text: &str) -> Result<bool, String> {
    match text {
        "on" | "true" => Ok(true),
        "off" | "false" => Ok(false),
        _ => Err("use on or off".into()),
    }
}

#[cfg(test)]
#[path = "../../tests/config/key.rs"]
mod tests;
