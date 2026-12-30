//! What a controller broadcasts before anyone connects to it.

use super::u16_at;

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

    pub fn name(self) -> &'static str {
        match self {
            Self::JoyConRight => "Joy-Con 2 (R)",
            Self::JoyConLeft => "Joy-Con 2 (L)",
            Self::ProController => "Pro Controller 2",
        }
    }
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
mod tests {
    use super::*;

    /// Captured from a real Pro Controller 2, without the company ID.
    const PAIRING: [u8; 24] = [
        0x01, 0x00, 0x03, 0x7e, 0x05, 0x69, 0x20, 0x00, 0x01, 0x00, 0, 0, 0, 0, 0, 0, 0x0f, 0, 0,
        0, 0, 0, 0, 0,
    ];

    fn with(offset: usize, bytes: &[u8]) -> [u8; 24] {
        let mut data = PAIRING;
        data[offset..offset + bytes.len()].copy_from_slice(bytes);
        data
    }

    #[test]
    fn recognizes_pairing_mode() {
        let ad = Advertisement::parse(&PAIRING).unwrap();
        assert_eq!(ad.model, Model::ProController);
        assert!(ad.is_pairing());
    }

    #[test]
    fn reads_the_host_in_display_order() {
        let data = with(10, &[0x5f, 0x11, 0x85, 0xeb, 0xf1, 0x48]);
        let ad = Advertisement::parse(&data).unwrap();
        assert_eq!(ad.host, Some([0x48, 0xf1, 0xeb, 0x85, 0x11, 0x5f]));
        assert!(!ad.is_pairing());
    }

    #[test]
    fn rejects_foreign_and_truncated_data() {
        assert_eq!(Advertisement::parse(&with(3, &[0x34, 0x12])), None);
        assert_eq!(Advertisement::parse(&with(5, &[0x34, 0x12])), None);
        assert_eq!(Advertisement::parse(&PAIRING[..12]), None);
        assert_eq!(Advertisement::parse(&[]), None);
    }
}
