//! What the flash memory of a Switch 1 Pro Controller holds.

use super::report::{ACCEL_COEFFICIENT, GYRO_COEFFICIENT};
use crate::gamepad::flash;
use crate::gamepad::sticks::{CENTER, RANGE, pack};

const MOTION: u32 = 0x6020;
const LEFT_STICK: u32 = 0x603D;
const RIGHT_STICK: u32 = 0x6046;
const COLORS: u32 = 0x6050;

/// There is no calibration by the user.
pub fn read(address: u32, size: u8) -> Vec<u8> {
    let regions = [
        (MOTION, motion()),
        (LEFT_STICK, sticks()),
        (COLORS, colors()),
    ];
    flash::read(&regions, address, size)
}

/// Reading at rest and coefficient, of the accelerometer and of the gyroscope.
fn motion() -> Vec<u8> {
    let sensors = [0, ACCEL_COEFFICIENT, 0, GYRO_COEFFICIENT];
    let axes = sensors.iter().flat_map(|&value| [value; 3]);
    axes.flat_map(i16::to_le_bytes).collect()
}

/// Both sticks together, because one follows the other.
fn sticks() -> Vec<u8> {
    const { assert!(LEFT_STICK + 9 == RIGHT_STICK) };
    let center = pack(CENTER, CENTER);
    let range = pack(RANGE, RANGE);
    // Left: above, center, below. Right: center, below, above.
    [range, center, range, center, range, range].concat()
}

/// Body, buttons and grips, in red, green and blue.
fn colors() -> Vec<u8> {
    let (dark, light) = ([0x32; 3], [0xFF; 3]);
    [dark, light, dark, dark].concat()
}

#[cfg(test)]
#[path = "../../../tests/gamepad/switch/flash.rs"]
mod tests;
