//! What a controller broadcasts before anyone connects to it.

use super::u16_at;
use crate::named::Named;

pub const COMPANY_ID: u16 = 0x0553;
const VENDOR_ID: u16 = 0x057E;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    JoyConRight,
    JoyConLeft,
    ProController,
}

impl Model {
    fn from_product_id(pid: u16) -> Option<Self> {
        match pid {
            0x2066 => Some(Self::JoyConRight),
            0x2067 => Some(Self::JoyConLeft),
            0x2069 => Some(Self::ProController),
            _ => None,
        }
    }

    pub fn is_joycon(self) -> bool {
        matches!(self, Self::JoyConLeft | Self::JoyConRight)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::JoyConRight => "Joy-Con 2 (R)",
            Self::JoyConLeft => "Joy-Con 2 (L)",
            Self::ProController => "Pro Controller 2",
        }
    }
}

impl Named for Model {
    const VALUES: &[(Self, &str)] = &[
        (Self::JoyConLeft, "left"),
        (Self::JoyConRight, "right"),
        (Self::ProController, "pro"),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Advertisement {
    pub model: Model,
    /// The paired host it is calling, or `None` while Sync is held.
    pub host: Option<[u8; 6]>,
}

impl Advertisement {
    /// Parses manufacturer data, without the leading company ID.
    pub fn parse(data: &[u8]) -> Option<Self> {
        if u16_at(data, 3)? != VENDOR_ID {
            return None;
        }
        let mut host: [u8; 6] = data.get(10..16)?.try_into().ok()?;
        host.reverse();
        Some(Self {
            model: Model::from_product_id(u16_at(data, 5)?)?,
            host: (host != [0; 6]).then_some(host),
        })
    }

    pub fn is_pairing(&self) -> bool {
        self.host.is_none()
    }
}

#[cfg(test)]
#[path = "../../tests/protocol/advertisement.rs"]
mod tests;
