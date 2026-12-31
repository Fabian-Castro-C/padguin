//! How gamepads of both Switch consoles tell where their sticks are.

use crate::protocol::calibration::Stick;

/// Sticks go from one to the other end of this range around the center. The
/// calibration in the flash memory says the same.
pub const CENTER: u16 = 0x800;
pub const RANGE: u16 = 0x700;

pub fn encode(stick: Stick) -> [u8; 3] {
    let level = |v: f32| (f32::from(CENTER) + v * f32::from(RANGE)).round() as u16;
    pack(level(stick.x), level(stick.y))
}

/// Puts two numbers of 12 bits in three bytes.
pub fn pack(x: u16, y: u16) -> [u8; 3] {
    let [a, b, c, _] = (u32::from(x) | u32::from(y) << 12).to_le_bytes();
    [a, b, c]
}

#[cfg(test)]
#[path = "../../tests/gamepad/sticks.rs"]
mod tests;
