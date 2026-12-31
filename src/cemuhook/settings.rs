//! Whether emulators can ask, and where.

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub enabled: bool,
    pub port: Port,
}

/// One that programs may use without permission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "i64")]
pub struct Port(u16);

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            // Where every emulator looks unless told otherwise.
            port: Port(26760),
        }
    }
}

impl Port {
    pub fn get(self) -> u16 {
        self.0
    }
}

impl TryFrom<i64> for Port {
    type Error = &'static str;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        let port = u16::try_from(value).ok().filter(|port| *port >= 1024);
        port.map(Self).ok_or("use a number from 1024 to 65535")
    }
}

#[cfg(test)]
#[path = "../../tests/cemuhook/settings.rs"]
mod tests;
