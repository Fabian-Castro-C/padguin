//! The input report common to all controllers.

use super::buttons::Buttons;
use super::u12_pair_at;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputReport {
    /// Goes up by one per report, so jumps reveal lost ones.
    pub counter: u32,
    pub buttons: Buttons,
    /// Raw, uncalibrated 12-bit axes.
    pub left_stick: (u16, u16),
    pub right_stick: (u16, u16),
}

impl InputReport {
    pub fn parse(data: &[u8]) -> Option<Self> {
        let u32_at = |offset: usize| {
            Some(u32::from_le_bytes(
                data.get(offset..offset + 4)?.try_into().ok()?,
            ))
        };
        Some(Self {
            counter: u32_at(0)?,
            buttons: Buttons(u32_at(4)?),
            left_stick: u12_pair_at(data, 10)?,
            right_stick: u12_pair_at(data, 13)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_field() {
        let mut data = [0u8; 63];
        data[0] = 7;
        data[4] = 0x08;
        data[10..13].copy_from_slice(&[0x23, 0x61, 0x45]);
        data[13..16].copy_from_slice(&[0xFF, 0x0F, 0x00]);
        let expected = InputReport {
            counter: 7,
            buttons: Buttons::A,
            left_stick: (0x123, 0x456),
            right_stick: (0xFFF, 0),
        };
        assert_eq!(InputReport::parse(&data), Some(expected));
    }

    #[test]
    fn rejects_short_reports() {
        assert_eq!(InputReport::parse(&[0; 15]), None);
    }
}
