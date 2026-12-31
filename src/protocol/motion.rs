//! Turns raw motion readings into physical units.

use super::advertisement::Model;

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

/// Units of gravity in each step of the accelerometer.
const ACCEL_STEP: f32 = 8.0 / 32767.0;
/// Bigger errors than this, in radians per second, mean there is no real data.
const WORST_BIAS: f32 = 0.5;

/// How to read the gyroscope of one controller.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gyroscope {
    /// Degrees per second in each step.
    step: f32,
    /// What it reads when nothing moves, in degrees per second.
    bias: [f32; 3],
}

impl Gyroscope {
    /// Where the factory stored the bias in the controller's flash.
    pub const BIAS_ADDRESS: u32 = 0x01_3044;
    pub const BIAS_SIZE: u8 = 12;

    /// Assumes there is no bias if the stored one is erased or impossible.
    pub fn new(model: Model, bias: &[u8]) -> Self {
        Self {
            // The Pro Controller has a different sensor.
            step: match model {
                Model::ProController => 0.07,
                Model::JoyConLeft | Model::JoyConRight => 2000.0 / 32767.0,
            },
            bias: parse_bias(bias).unwrap_or_default(),
        }
    }
}

fn parse_bias(data: &[u8]) -> Option<[f32; 3]> {
    let (axes, _) = data.get(..12)?.as_chunks::<4>();
    let axes = [axes[0], axes[1], axes[2]].map(f32::from_le_bytes);
    let is_plausible = axes.iter().all(|a| a.abs() < WORST_BIAS);
    is_plausible.then(|| axes.map(f32::to_degrees))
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
    pub fn calibrated(&self, gyroscope: &Gyroscope, clock: u32) -> Motion {
        let [x, y, z] = self.gyro.map(|v| f32::from(v) * gyroscope.step);
        let [bx, by, bz] = gyroscope.bias;
        Motion {
            gyro: upright([x - bx, y - by, z - bz]),
            accel: upright(self.accel.map(|v| f32::from(v) * ACCEL_STEP)),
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
