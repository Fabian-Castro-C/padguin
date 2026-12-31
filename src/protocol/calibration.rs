//! Turns raw stick readings into positions between -1 and 1.

use super::u12_pair_at;

/// Share of the travel around the center that counts as "not touched".
const DEADZONE: f32 = 0.08;

/// Where a stick's calibration lives in the controller's flash.
#[derive(Debug, Clone, Copy)]
pub struct StickMemory {
    /// Written when the user calibrates on the console. Erased otherwise.
    pub user: u32,
    pub factory: u32,
}

impl StickMemory {
    /// The left stick of a Pro Controller, or the only stick of a Joy-Con.
    pub const PRIMARY: Self = Self {
        user: 0x1F_C042,
        factory: 0x01_30A8,
    };
    pub const SECONDARY: Self = Self {
        user: 0x1F_C062,
        factory: 0x01_30E8,
    };
}

/// A calibrated position. Right and up are positive.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stick {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StickCalibration {
    center: (u16, u16),
    /// Travel from the center towards right and up.
    above: (u16, u16),
    /// Travel from the center towards left and down.
    below: (u16, u16),
}

impl Default for StickCalibration {
    fn default() -> Self {
        Self {
            center: (2048, 2048),
            above: (1500, 1500),
            below: (1500, 1500),
        }
    }
}

impl StickCalibration {
    pub const SIZE: u8 = 9;

    /// Returns `None` for erased or impossible data.
    pub fn parse(data: &[u8]) -> Option<Self> {
        let calibration = Self {
            center: u12_pair_at(data, 0)?,
            above: u12_pair_at(data, 3)?,
            below: u12_pair_at(data, 6)?,
        };
        calibration.is_plausible().then_some(calibration)
    }

    fn is_plausible(&self) -> bool {
        let axis = |center: u16, above: u16, below: u16| {
            above > 0 && below > 0 && below <= center && center + above <= 0xFFF
        };
        axis(self.center.0, self.above.0, self.below.0)
            && axis(self.center.1, self.above.1, self.below.1)
    }

    pub fn apply(&self, raw: (u16, u16)) -> Stick {
        let x = axis(raw.0, self.center.0, self.above.0, self.below.0);
        let y = axis(raw.1, self.center.1, self.above.1, self.below.1);
        with_deadzone(x, y)
    }
}

fn axis(raw: u16, center: u16, above: u16, below: u16) -> f32 {
    let offset = f32::from(raw) - f32::from(center);
    let travel = if offset >= 0.0 { above } else { below };
    (offset / f32::from(travel)).clamp(-1.0, 1.0)
}

/// Uses the distance from the center, so diagonals are not pulled to an axis,
/// and rescales the rest so that movement starts smoothly from zero.
fn with_deadzone(x: f32, y: f32) -> Stick {
    let distance = x.hypot(y);
    if distance <= DEADZONE {
        return Stick::default();
    }
    let reach = distance.max(1.0);
    let scale = (distance - DEADZONE) / (reach - DEADZONE) * reach / distance;
    Stick {
        x: x * scale,
        y: y * scale,
    }
}

#[cfg(test)]
#[path = "../../tests/protocol/calibration.rs"]
mod tests;
