//! Turns raw motion readings into physical units.

/// What the sensors felt. With the controller flat on a table, X points right,
/// Y points up and Z points at the player.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Motion {
    /// Degrees per second around each axis.
    pub gyro: [f32; 3],
    /// In units of gravity. At rest it points up.
    pub accel: [f32; 3],
    /// The controller's clock, in milliseconds. It wraps around.
    pub clock: u32,
}

/// Raw readings, in the order and direction the controller reports them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RawMotion {
    pub gyro: [i16; 3],
    pub accel: [i16; 3],
}

const GYRO_RANGE: f32 = 2000.0;
const ACCEL_RANGE: f32 = 8.0;
/// Bigger errors than this, in radians per second, mean there is no real data.
const WORST_BIAS: f32 = 0.5;

/// What the gyroscope reads when nothing moves, in degrees per second.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GyroBias([f32; 3]);

impl GyroBias {
    /// Where the factory stored it in the controller's flash.
    pub const ADDRESS: u32 = 0x01_3044;
    pub const SIZE: u8 = 12;

    /// Returns `None` for erased or impossible data.
    pub fn parse(data: &[u8]) -> Option<Self> {
        let (axes, _) = data.get(..12)?.as_chunks::<4>();
        let axes = [axes[0], axes[1], axes[2]].map(f32::from_le_bytes);
        let is_plausible = axes.iter().all(|a| a.abs() < WORST_BIAS);
        is_plausible.then(|| Self(axes.map(f32::to_degrees)))
    }
}

impl Motion {
    /// The same movement seen from a controller held another way.
    pub fn turned(&self, turn: fn([f32; 3]) -> [f32; 3]) -> Self {
        Self {
            gyro: turn(self.gyro),
            accel: turn(self.accel),
            clock: self.clock,
        }
    }
}

impl RawMotion {
    pub fn calibrated(&self, bias: GyroBias, clock: u32) -> Motion {
        let [x, y, z] = self.gyro.map(|v| f32::from(v) * GYRO_RANGE / 32767.0);
        let [bx, by, bz] = bias.0;
        Motion {
            gyro: upright([x - bx, y - by, z - bz]),
            accel: upright(self.accel.map(|v| f32::from(v) * ACCEL_RANGE / 32767.0)),
            clock,
        }
    }
}

/// The sensor sits flat: its Y axis points away from the player and Z up.
fn upright([x, y, z]: [f32; 3]) -> [f32; 3] {
    [x, z, -y]
}

#[cfg(test)]
#[path = "../../tests/protocol/motion.rs"]
mod tests;
