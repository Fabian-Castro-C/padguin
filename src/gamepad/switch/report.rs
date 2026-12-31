//! What a Switch 1 Pro Controller sends, byte by byte.
//!
//! The kernel's `hid-nintendo.c` documents most of it.

use crate::controller::State;
use crate::protocol::buttons::Buttons;
use crate::protocol::calibration::Stick;
use crate::protocol::motion::Motion;

pub const SUBCOMMAND_REPLY: u8 = 0x21;
const INPUT: u8 = 0x30;
pub const USB_REPLY: u8 = 0x81;
pub const RUMBLE_AND_SUBCOMMAND: u8 = 0x01;
pub const RUMBLE: u8 = 0x10;
pub const USB_COMMAND: u8 = 0x80;

pub const SIZE: usize = 64;
pub type Report = [u8; SIZE];

/// Describes the reports above to the HID layer. Drivers for this controller know
/// what is inside of them, so it only gives their size.
#[rustfmt::skip]
pub const DESCRIPTOR: &[u8] = &[
    0x05, 0x01, 0x09, 0x04, 0xA1, 0x01,
    0x06, 0x01, 0xFF, 0x15, 0x00, 0x26, 0xFF, 0x00, 0x75, 0x08, 0x95, 0x3F,
    0x85, INPUT, 0x09, 0x01, 0x81, 0x03,
    0x85, SUBCOMMAND_REPLY, 0x09, 0x02, 0x81, 0x03,
    0x85, USB_REPLY, 0x09, 0x03, 0x81, 0x03,
    0x85, RUMBLE_AND_SUBCOMMAND, 0x09, 0x04, 0x91, 0x83,
    0x85, RUMBLE, 0x09, 0x05, 0x91, 0x83,
    0x85, USB_COMMAND, 0x09, 0x06, 0x91, 0x83,
    0xC0,
];

/// Full, and powered by the cable.
const BATTERY_FULL: u8 = 0x81;
/// The kernel only repeats vibration while this is not zero.
const VIBRATOR_READY: u8 = 0x09;

/// Sticks go from one to the other end of this range around the center. The
/// calibration in the flash memory says the same.
pub const STICK_CENTER: u16 = 0x800;
pub const STICK_RANGE: u16 = 0x700;

/// Readings at one unit of gravity, and at one degree per second.
const ACCEL_PER_G: f32 = 4096.0;
const GYRO_PER_DEGREE: f32 = GYRO_COEFFICIENT as f32 / 936.0;
/// Goes in the flash memory. Real ones have this value too.
pub const GYRO_COEFFICIENT: i16 = 13371;
pub const ACCEL_COEFFICIENT: i16 = 16384;

/// These have the same place as in the reports of a Switch 2 controller. The rest
/// do not exist on this one.
const BUTTONS: [Buttons; 18] = [
    Buttons::Y,
    Buttons::X,
    Buttons::B,
    Buttons::A,
    Buttons::R,
    Buttons::ZR,
    Buttons::MINUS,
    Buttons::PLUS,
    Buttons::RIGHT_STICK,
    Buttons::LEFT_STICK,
    Buttons::HOME,
    Buttons::CAPTURE,
    Buttons::DOWN,
    Buttons::UP,
    Buttons::RIGHT,
    Buttons::LEFT,
    Buttons::L,
    Buttons::ZL,
];

/// The part that every report about the controller has: battery, buttons and
/// sticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Controls([u8; 11]);

impl Controls {
    pub fn new(state: &State) -> Self {
        let held = BUTTONS.iter().filter(|b| state.buttons.contains(**b));
        let held = held.fold(Buttons::default(), |all, &b| all | b);
        let [right, middle, left, _] = held.0.to_le_bytes();
        let [a, b, c] = stick(state.left_stick);
        let [d, e, f] = stick(state.right_stick);
        let battery = BATTERY_FULL;
        Self([
            battery,
            right,
            middle,
            left,
            a,
            b,
            c,
            d,
            e,
            f,
            VIBRATOR_READY,
        ])
    }
}

/// Starts a report with what the player holds.
pub fn with_controls(id: u8, sequence: u8, controls: &Controls) -> Report {
    let mut report = [0; SIZE];
    report[..2].copy_from_slice(&[id, sequence]);
    report[2..13].copy_from_slice(&controls.0);
    report
}

pub fn input(sequence: u8, controls: &Controls, motion: &Motion) -> Report {
    let mut report = with_controls(INPUT, sequence, controls);
    // Real ones measure three times between reports.
    let (samples, _) = report[13..49].as_chunks_mut::<12>();
    samples.fill(sample(motion));
    report
}

fn stick(stick: Stick) -> [u8; 3] {
    let level = |v: f32| (f32::from(STICK_CENTER) + v * f32::from(STICK_RANGE)).round() as u16;
    pack(level(stick.x), level(stick.y))
}

/// Puts two numbers of 12 bits in three bytes.
pub fn pack(x: u16, y: u16) -> [u8; 3] {
    let [a, b, c, _] = (u32::from(x) | u32::from(y) << 12).to_le_bytes();
    [a, b, c]
}

/// Acceleration, then rotation. Here X points away from the player, Y points left
/// and Z points up.
fn sample(motion: &Motion) -> [u8; 12] {
    let turned = |[x, y, z]: [f32; 3], scale: f32| [-z, -x, y].map(|v| (v * scale).round() as i16);
    let accel = turned(motion.accel, ACCEL_PER_G);
    let gyro = turned(motion.gyro, GYRO_PER_DEGREE);
    let mut bytes = [0; 12];
    let (chunks, _) = bytes.as_chunks_mut();
    for (chunk, value) in chunks.iter_mut().zip(accel.into_iter().chain(gyro)) {
        *chunk = value.to_le_bytes();
    }
    bytes
}

#[cfg(test)]
#[path = "../../../tests/gamepad/switch/report.rs"]
mod tests;
