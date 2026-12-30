//! Switch 2 controller protocol: identifiers, command framing and reports.
//!
//! This module does no I/O, so all of it can be tested without hardware.

pub const COMPANY_ID: u16 = 0x0553;
const VENDOR_ID: u16 = 0x057E;

/// Features needed for buttons and sticks.
pub const FEATURES_BASIC: u8 = 0x03;

/// 128-bit characteristic UUIDs, in the little-endian order ATT uses.
pub const UUID_INPUT: [u8; 16] = uuid(0xab7de9be_89fe_49ad_828f_118f09df7fd2);
pub const UUID_COMMAND: [u8; 16] = uuid(0x649d4ac9_8eb7_4e6c_af44_1ea54fe5f005);
pub const UUID_RESPONSE: [u8; 16] = uuid(0xc765a961_d9d8_4d36_a20a_5315b111836a);

const fn uuid(value: u128) -> [u8; 16] {
    value.to_le_bytes()
}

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
    /// True when Sync was held; false when it is calling a host it knows.
    pub pairing: bool,
}

impl Advertisement {
    /// Parses manufacturer data, without the leading company ID.
    pub fn parse(data: &[u8]) -> Option<Self> {
        if u16_at(data, 3)? != VENDOR_ID {
            return None;
        }
        Some(Self {
            model: Model::from_product_id(u16_at(data, 5)?)?,
            pairing: data.get(10..16)?.iter().all(|&b| b == 0),
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Command {
    SetPlayerLeds(u8),
    InitFeatures(u8),
    EnableFeatures(u8),
}

impl Command {
    fn ids(self) -> (u8, u8) {
        match self {
            Self::SetPlayerLeds(_) => (0x09, 0x07),
            Self::InitFeatures(_) => (0x0C, 0x02),
            Self::EnableFeatures(_) => (0x0C, 0x04),
        }
    }

    pub fn encode(self) -> Vec<u8> {
        let (id, sub) = self.ids();
        let (Self::SetPlayerLeds(arg) | Self::InitFeatures(arg) | Self::EnableFeatures(arg)) = self;
        vec![id, 0x91, 0x01, sub, 0x00, 4, 0x00, 0x00, arg, 0, 0, 0]
    }

    pub fn is_acknowledged_by(self, response: &[u8]) -> bool {
        response.len() >= 8 && response[0] == self.ids().0 && response[1] == 0x01
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Buttons(pub u32);

impl Buttons {
    const NAMES: [(u32, &'static str); 25] = [
        (1 << 0, "Y"),
        (1 << 1, "X"),
        (1 << 2, "B"),
        (1 << 3, "A"),
        (1 << 4, "SR(R)"),
        (1 << 5, "SL(R)"),
        (1 << 6, "R"),
        (1 << 7, "ZR"),
        (1 << 8, "Minus"),
        (1 << 9, "Plus"),
        (1 << 10, "RStick"),
        (1 << 11, "LStick"),
        (1 << 12, "Home"),
        (1 << 13, "Capture"),
        (1 << 14, "C"),
        (1 << 16, "Down"),
        (1 << 17, "Up"),
        (1 << 18, "Right"),
        (1 << 19, "Left"),
        (1 << 20, "SR(L)"),
        (1 << 21, "SL(L)"),
        (1 << 22, "L"),
        (1 << 23, "ZL"),
        (1 << 24, "GR"),
        (1 << 25, "GL"),
    ];

    pub fn names(self) -> Vec<&'static str> {
        Self::NAMES
            .iter()
            .filter(|(mask, _)| self.0 & mask != 0)
            .map(|&(_, name)| name)
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputReport {
    pub buttons: Buttons,
    /// Raw, uncalibrated 12-bit axes.
    pub left_stick: (u16, u16),
    pub right_stick: (u16, u16),
}

impl InputReport {
    pub fn parse(data: &[u8]) -> Option<Self> {
        Some(Self {
            buttons: Buttons(u32::from_le_bytes(data.get(4..8)?.try_into().ok()?)),
            left_stick: stick(data.get(10..13)?),
            right_stick: stick(data.get(13..16)?),
        })
    }
}

fn stick(b: &[u8]) -> (u16, u16) {
    let (b0, b1, b2) = (u16::from(b[0]), u16::from(b[1]), u16::from(b[2]));
    (b0 | (b1 & 0x0F) << 8, b1 >> 4 | b2 << 4)
}

pub fn u16_at(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn advertisement(pid: u16, host: [u8; 6]) -> Vec<u8> {
        let mut data = vec![0; 16];
        data[3..5].copy_from_slice(&VENDOR_ID.to_le_bytes());
        data[5..7].copy_from_slice(&pid.to_le_bytes());
        data[10..16].copy_from_slice(&host);
        data
    }

    #[test]
    fn recognizes_a_pro_controller_in_pairing_mode() {
        let ad = Advertisement::parse(&advertisement(0x2069, [0; 6])).unwrap();
        assert_eq!(ad.model, Model::ProController);
        assert!(ad.pairing);
    }

    #[test]
    fn a_known_host_address_means_not_pairing() {
        let ad = Advertisement::parse(&advertisement(0x2067, [1, 2, 3, 4, 5, 6])).unwrap();
        assert_eq!(ad.model, Model::JoyConLeft);
        assert!(!ad.pairing);
    }

    #[test]
    fn rejects_foreign_and_truncated_advertisements() {
        assert_eq!(Advertisement::parse(&advertisement(0x1234, [0; 6])), None);
        assert_eq!(
            Advertisement::parse(&advertisement(0x2069, [0; 6])[..12]),
            None
        );
        assert_eq!(Advertisement::parse(&[]), None);
    }

    #[test]
    fn frames_commands() {
        assert_eq!(
            Command::SetPlayerLeds(1).encode(),
            [0x09, 0x91, 0x01, 0x07, 0, 4, 0, 0, 1, 0, 0, 0]
        );
        assert!(Command::SetPlayerLeds(1).is_acknowledged_by(&[0x09, 0x01, 0, 0, 0, 0, 0, 0]));
        assert!(!Command::SetPlayerLeds(1).is_acknowledged_by(&[0x0C, 0x01, 0, 0, 0, 0, 0, 0]));
    }

    #[test]
    fn parses_buttons_and_sticks() {
        let mut data = [0u8; 63];
        data[4..8].copy_from_slice(&0x0200_0008u32.to_le_bytes());
        data[10..13].copy_from_slice(&[0x23, 0x61, 0x45]);
        let report = InputReport::parse(&data).unwrap();
        assert_eq!(report.buttons.names(), ["A", "GL"]);
        assert_eq!(report.left_stick, (0x123, 0x456));
    }

    #[test]
    fn rejects_short_reports() {
        assert_eq!(InputReport::parse(&[0; 15]), None);
    }

    #[test]
    fn uuids_are_little_endian() {
        assert_eq!(UUID_INPUT[0], 0xd2);
        assert_eq!(UUID_INPUT[15], 0xab);
    }
}
