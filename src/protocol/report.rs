//! The input report common to all controllers.

use super::buttons::Buttons;
use super::motion::RawMotion;
use super::{u12_pair_at, u16_at};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputReport {
    /// The controller's clock, in milliseconds.
    pub clock: u32,
    pub buttons: Buttons,
    /// Raw, uncalibrated 12-bit axes.
    pub left_stick: (u16, u16),
    pub right_stick: (u16, u16),
    pub motion: RawMotion,
}

impl InputReport {
    pub fn parse(data: &[u8]) -> Option<Self> {
        let u32_at = |offset: usize| {
            Some(u32::from_le_bytes(
                data.get(offset..offset + 4)?.try_into().ok()?,
            ))
        };
        let axes = |offset: usize| {
            let axis = |i: usize| u16_at(data, offset + 2 * i).map(u16::cast_signed);
            Some([axis(0)?, axis(1)?, axis(2)?])
        };
        Some(Self {
            clock: u32_at(0)?,
            buttons: Buttons(u32_at(4)?),
            left_stick: u12_pair_at(data, 10)?,
            right_stick: u12_pair_at(data, 13)?,
            motion: RawMotion {
                accel: axes(0x30)?,
                gyro: axes(0x36)?,
            },
        })
    }
}

#[cfg(test)]
#[path = "../../tests/protocol/report.rs"]
mod tests;
