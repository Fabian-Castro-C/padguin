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
    pub optical: Optical,
}

/// What the sensor in the rail of a Joy-Con sees. All zero if there is none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Optical {
    /// Grows to the right and towards the user, and wraps around.
    pub position: (u16, u16),
    /// Higher when the picture is worse.
    pub roughness: u16,
    pub distance: u16,
}

impl Optical {
    const FARTHEST: u16 = 1000;
    const ROUGHEST: u16 = 4000;

    /// Returns `None` if nothing is close enough to follow.
    pub fn slide(&self) -> Option<(u16, u16)> {
        let is_close = (1..Self::FARTHEST).contains(&self.distance);
        (is_close && self.roughness < Self::ROUGHEST).then_some(self.position)
    }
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
            optical: Optical {
                position: (u16_at(data, 0x10)?, u16_at(data, 0x12)?),
                roughness: u16_at(data, 0x14)?,
                distance: u16_at(data, 0x16)?,
            },
        })
    }
}

#[cfg(test)]
#[path = "../../tests/protocol/report.rs"]
mod tests;
