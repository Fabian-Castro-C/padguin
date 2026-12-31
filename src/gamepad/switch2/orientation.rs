//! Real controllers do not send how fast they turn but which way they point, as a
//! quaternion. This one starts at a made up position and turns from there.

use super::report::flat;
use crate::protocol::motion::Motion;

/// Real ones measure this many times each second, and count time in these steps.
const STEPS_PER_SECOND: u32 = 800;
const MILLISECONDS: u32 = 1000;
/// After a longer pause nobody knows how much it turned.
const LONGEST_PAUSE: u32 = STEPS_PER_SECOND / 4;

const ACCEL_PER_G: f32 = i32::MAX as f32 / 8.0;

/// Bits of each number in a packed quaternion.
const PRECISION: u32 = 31;

pub const SIZE: usize = 30;
pub type Packed = [u8; SIZE];

pub struct Orientation {
    rotation: Quaternion,
    clock: Option<u32>,
    /// Time that does not fill a step yet, in thousandths of a step.
    rest: u32,
    steps: u32,
}

impl Default for Orientation {
    fn default() -> Self {
        Self {
            rotation: Quaternion([1.0, 0.0, 0.0, 0.0]),
            clock: None,
            rest: 0,
            steps: 0,
        }
    }
}

impl Orientation {
    /// Turns along with the controller. Returns `None` while no time passes: SDL
    /// divides by the time between measurements, and zero would crash the game.
    pub fn follow(&mut self, motion: &Motion) -> Option<Packed> {
        let last = self.clock.replace(motion.clock)?;
        // A clock that goes back belongs to another controller.
        let elapsed = motion.clock.wrapping_sub(last).min(MILLISECONDS);
        let time = self.rest + elapsed * STEPS_PER_SECOND;
        self.rest = time % MILLISECONDS;
        let steps = time / MILLISECONDS;
        if steps == 0 {
            return None;
        }
        self.steps = self.steps.wrapping_add(steps);
        if steps <= LONGEST_PAUSE {
            let seconds = f64::from(steps) / f64::from(STEPS_PER_SECOND);
            self.rotation = Quaternion::turn(motion.gyro, seconds).then(self.rotation);
        }
        Some(self.pack(steps, motion.accel))
    }

    fn pack(&self, steps: u32, accel: [f32; 3]) -> Packed {
        let mut packed = [0; SIZE];
        let time = self.steps & 0xFFF | steps << 12;
        packed[..3].copy_from_slice(&time.to_le_bytes()[..3]);
        packed[4..16].copy_from_slice(&self.rotation.pack());
        let accel = flat(accel).map(|v| ((v * ACCEL_PER_G) as i32).to_le_bytes());
        packed[16..28].copy_from_slice(accel.as_flattened());
        packed
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Quaternion([f64; 4]);

impl Quaternion {
    /// How much something turns at that many degrees per second around each axis.
    fn turn(gyro: [f32; 3], seconds: f64) -> Self {
        let [x, y, z] = gyro.map(|v| f64::from(v).to_radians() * seconds / 2.0);
        let half = (x * x + y * y + z * z).sqrt();
        let scale = if half > 0.0 { half.sin() / half } else { 1.0 };
        // The axes of the controller, in the order it uses here.
        Self([half.cos(), -y * scale, z * scale, x * scale])
    }

    /// This turn after `first`.
    fn then(self, first: Self) -> Self {
        let ([a, b, c, d], [e, f, g, h]) = (self.0, first.0);
        let product = [
            a * e - b * f - c * g - d * h,
            a * f + b * e + c * h - d * g,
            a * g - b * h + c * e + d * f,
            a * h + b * g - c * f + d * e,
        ];
        // Keeps its length at one, despite rounding.
        let length = product.iter().map(|v| v * v).sum::<f64>().sqrt();
        Self(product.map(|v| v / length))
    }

    /// Says which number is the largest, and the rest as a share of it.
    fn pack(self) -> [u8; 12] {
        let size = |i: &usize| self.0[*i].abs();
        let largest = (0..4)
            .max_by(|a, b| size(a).total_cmp(&size(b)))
            .unwrap_or(0);
        let share = |i: usize| {
            let share = self.0[(largest + i) % 4] / self.0[largest];
            let most = f64::from((1u32 << PRECISION) - 1);
            ((share + 1.0) / 2.0 * most) as u128
        };
        let which = (largest as u128 + 3) % 4;
        let bits =
            which | share(1) << 3 | share(2) << (3 + PRECISION) | share(3) << (3 + 2 * PRECISION);
        let mut packed = [0; 12];
        packed.copy_from_slice(&bits.to_le_bytes()[..12]);
        packed
    }
}

#[cfg(test)]
#[path = "../../../tests/gamepad/switch2/orientation.rs"]
mod tests;
