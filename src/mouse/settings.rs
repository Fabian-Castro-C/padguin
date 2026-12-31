//! How the user wants to move the pointer.

use std::fmt;

use serde::Deserialize;

use super::Clicks;
use crate::protocol::buttons::Buttons;
use crate::remap::{self, Remap};

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Whether a Joy-Con that stands on a table is a mouse.
    pub table: bool,
    pub table_speed: Speed,
    /// When turning the controller moves the pointer.
    pub gyro: Gyro,
    pub gyro_speed: Speed,
    /// What the buttons of a Joy-Con do on a table.
    pub buttons: Remap,
}

/// Only what the user wrote.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Changes {
    table: Option<bool>,
    table_speed: Option<Speed>,
    gyro: Option<Gyro>,
    gyro_speed: Option<Speed>,
    buttons: Remap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum Gyro {
    Off,
    Always,
    While(Buttons),
}

/// Two is twice as fast as usual.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(try_from = "f64")]
pub struct Speed(f32);

impl Default for Settings {
    fn default() -> Self {
        // The index finger rests on L or R, and the next one on ZL or ZR.
        let buttons = [
            (Buttons::L, Clicks::LEFT),
            (Buttons::R, Clicks::LEFT),
            (Buttons::ZL, Clicks::RIGHT),
            (Buttons::ZR, Clicks::RIGHT),
            (Buttons::LEFT_STICK, Clicks::MIDDLE),
            (Buttons::RIGHT_STICK, Clicks::MIDDLE),
        ];
        Self {
            table: true,
            table_speed: Speed(1.0),
            gyro: Gyro::Off,
            gyro_speed: Speed(1.0),
            buttons: buttons.into_iter().collect(),
        }
    }
}

impl Settings {
    pub fn with(&self, changes: &Changes) -> Self {
        Self {
            table: changes.table.unwrap_or(self.table),
            table_speed: changes.table_speed.unwrap_or(self.table_speed),
            gyro: changes.gyro.unwrap_or(self.gyro),
            gyro_speed: changes.gyro_speed.unwrap_or(self.gyro_speed),
            buttons: self.buttons.with(&changes.buttons),
        }
    }
}

impl Speed {
    pub fn get(self) -> f32 {
        self.0
    }
}

impl fmt::Display for Gyro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Off => f.write_str("off"),
            Self::Always => f.write_str("always"),
            Self::While(button) => f.write_str(&button.names().join("+")),
        }
    }
}

impl TryFrom<f64> for Speed {
    type Error = &'static str;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        if (0.1..=10.0).contains(&value) {
            Ok(Self(value as f32))
        } else {
            Err("use a number from 0.1 to 10")
        }
    }
}

impl TryFrom<String> for Gyro {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        match text.trim().to_lowercase().as_str() {
            "off" => Ok(Self::Off),
            "always" => Ok(Self::Always),
            name => remap::button(name)
                .map(Self::While)
                .map_err(|e| format!("{e}. Use one, \"always\" or \"off\"")),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/mouse/settings.rs"]
mod tests;
