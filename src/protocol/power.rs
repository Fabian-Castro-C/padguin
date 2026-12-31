//! How much battery a controller has left.

use std::fmt;

use super::advertisement::Model;
use super::uuid;

pub const FULL: u8 = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Power {
    /// From 0 to [`FULL`].
    pub level: u8,
    pub charging: bool,
}

/// The report that only this model has. Unlike the common one, it includes the
/// battery level. It can be read at any time, without subscribing.
pub fn characteristic(model: Model) -> [u8; 16] {
    uuid(match model {
        Model::JoyConLeft => 0xcc1bbbb5_7354_4d32_a716_a81cb241a32a,
        Model::JoyConRight => 0xd5a9e01e_2ffc_4cca_b20c_8b67142bf442,
        Model::ProController => 0x7492866c_ec3e_4619_8258_32755ffcc0f8,
    })
}

impl Power {
    pub fn parse(report: &[u8]) -> Option<Self> {
        let info = *report.get(1)?;
        let level = info >> 2 & 0x0F;
        (level <= FULL).then_some(Self {
            level,
            charging: info & 0b10 != 0,
        })
    }

    pub fn percent(self) -> u8 {
        (u16::from(self.level) * 100 / u16::from(FULL)) as u8
    }

    pub fn is_low(self) -> bool {
        self.level <= 1 && !self.charging
    }

    /// A single word, such as `7` or `7+` while charging.
    pub fn encode(self) -> String {
        format!("{}{}", self.level, if self.charging { "+" } else { "" })
    }

    /// Undoes [`Power::encode`].
    pub fn decode(word: &str) -> Option<Self> {
        let level = word.trim_end_matches('+').parse().ok()?;
        (level <= FULL).then_some(Self {
            level,
            charging: word.ends_with('+'),
        })
    }
}

impl fmt::Display for Power {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let charging = if self.charging { ", charging" } else { "" };
        write!(f, "{}%{charging}", self.percent())
    }
}

#[cfg(test)]
#[path = "../../tests/protocol/power.rs"]
mod tests;
