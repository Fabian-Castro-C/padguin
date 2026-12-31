//! Moves the pointer by turning the controller.
//!
//! Turning it sideways counts around the vertical, however the player holds it.

use super::Pointing;
use super::settings::{Gyro, Settings};
use super::stopwatch::Stopwatch;
use crate::controller::State;
use crate::protocol::motion::Motion;

/// Steps of a mouse for each degree.
const STEPS_PER_DEGREE: f32 = 25.0;
/// Slower than this, in degrees per second, it is mostly the hand shaking.
const STEADY: f32 = 2.0;
/// Nobody turns exactly around the vertical. This much less still counts in full.
const SLACK: f32 = 1.4;
/// How long it takes to correct where up is, in seconds.
const PATIENCE: f32 = 0.5;

#[derive(Debug, Default)]
pub struct Aim {
    stopwatch: Stopwatch,
    /// Where up is for the controller. Has a length of one.
    up: Option<[f32; 3]>,
}

impl Aim {
    /// Returns `None` if the user does not aim like this.
    pub fn follow(&mut self, state: &State, mouse: &Settings) -> Option<Pointing> {
        let seconds = self.stopwatch.lap(state.motion.clock);
        let held = match mouse.gyro {
            Gyro::Off => return None,
            Gyro::Always => true,
            Gyro::While(buttons) => state.buttons.contains(buttons),
        };
        let up = self.look_up(&state.motion, seconds);
        if !held {
            return Some(Pointing::default());
        }
        let [x, y, z] = state.motion.gyro;
        let around = y * up[1] + z * up[2];
        let around = (around.abs() * SLACK).min(y.hypot(z)).copysign(around);
        let steady = (x.hypot(around) / STEADY).min(1.0);
        let step = STEPS_PER_DEGREE * mouse.gyro_speed.get() * steady * seconds;
        Some(Pointing {
            x: -around * step,
            y: -x * step,
            ..Pointing::default()
        })
    }

    /// Follows the turns, which are quick, and the accelerometer in the long run.
    fn look_up(&mut self, motion: &Motion, seconds: f32) -> [f32; 3] {
        let up = match self.up.filter(|_| seconds > 0.0) {
            None => motion.accel,
            Some([x, y, z]) => {
                let [gx, gy, gz] = motion.gyro.map(|v| v.to_radians() * seconds);
                let turned = [
                    x + y * gz - z * gy,
                    y + z * gx - x * gz,
                    z + x * gy - y * gx,
                ];
                let trust = (seconds / PATIENCE).min(1.0);
                std::array::from_fn(|i| turned[i] + (motion.accel[i] - turned[i]) * trust)
            }
        };
        let length = up.iter().map(|v| v * v).sum::<f32>().sqrt();
        let up = if length > 0.0 {
            up.map(|v| v / length)
        } else {
            [0.0, 1.0, 0.0]
        };
        self.up = Some(up);
        up
    }
}

#[cfg(test)]
#[path = "../../tests/mouse/aim.rs"]
mod tests;
