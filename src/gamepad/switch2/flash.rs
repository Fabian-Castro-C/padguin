//! What the flash memory of a Switch 2 Pro Controller holds.

use crate::gamepad::flash;
use crate::gamepad::sticks::{CENTER, RANGE, pack};

const SERIAL: u32 = 0x01_3002;
const SERIAL_SIZE: usize = 16;
const GYRO_BIAS: u32 = 0x01_3044;
const LEFT_STICK: u32 = 0x01_30A8;
const RIGHT_STICK: u32 = 0x01_30E8;
const ACCEL_BIAS: u32 = 0x01_310C;

/// There is no calibration by the user. The serial number comes from the
/// address of the `gamepad`.
pub fn read(gamepad: [u8; 6], address: u32, size: u8) -> Vec<u8> {
    let no_bias = vec![0; 12];
    let regions = [
        (SERIAL, serial(gamepad)),
        (GYRO_BIAS, no_bias.clone()),
        (LEFT_STICK, stick()),
        (RIGHT_STICK, stick()),
        (ACCEL_BIAS, no_bias),
    ];
    flash::read(&regions, address, size)
}

/// Programs tell gamepads apart by this.
fn serial(gamepad: [u8; 6]) -> Vec<u8> {
    let text: String = gamepad.iter().map(|byte| format!("{byte:02X}")).collect();
    let mut serial = text.into_bytes();
    serial.resize(SERIAL_SIZE, 0);
    serial
}

/// Center, above and below.
fn stick() -> Vec<u8> {
    let range = pack(RANGE, RANGE);
    [pack(CENTER, CENTER), range, range].concat()
}

#[cfg(test)]
#[path = "../../../tests/gamepad/switch2/flash.rs"]
mod tests;
