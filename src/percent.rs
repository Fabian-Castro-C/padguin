//! A share of a whole, from 0 to 100.

use std::fmt;

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "i64")]
pub struct Percent(u8);

impl Percent {
    pub const FULL: Self = Self(100);

    pub fn new(value: u8) -> Option<Self> {
        (value <= 100).then_some(Self(value))
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::new(text.trim_end_matches('%').parse().ok()?)
    }

    pub fn get(self) -> u8 {
        self.0
    }

    pub fn of(self, whole: u16) -> u16 {
        (u32::from(whole) * u32::from(self.0) / 100) as u16
    }

    /// Goes to the next multiple of `size`, up or down.
    pub fn step(self, up: bool, size: u8) -> Self {
        let next = if up {
            (self.0 / size + 1) * size
        } else {
            self.0.div_ceil(size).saturating_sub(1) * size
        };
        Self(next.min(100))
    }
}

impl Default for Percent {
    fn default() -> Self {
        Self::FULL
    }
}

impl TryFrom<i64> for Percent {
    type Error = &'static str;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        let small = u8::try_from(value).ok();
        small
            .and_then(Self::new)
            .ok_or("use a number from 0 to 100")
    }
}

impl fmt::Display for Percent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}%", self.0)
    }
}

#[cfg(test)]
#[path = "../tests/percent.rs"]
mod tests;
