//! What a Switch 2 Pro Controller sends over USB, byte by byte. Programs choose
//! between two reports.

use std::f32::consts::PI;

use super::orientation::Packed;
use crate::controller::State;
use crate::gamepad::sticks;
use crate::protocol::buttons::Buttons;
use crate::usb::hid::Report;

/// The one that all Switch 2 controllers have, and also the one that ours send over
/// Bluetooth.
pub const COMMON: u8 = 0x05;
/// The one that only this controller has.
pub const PRO: u8 = 0x09;

/// Full, and powered by the cable.
const BATTERY_FULL: u8 = 9 << 2 | 1;
/// Real ones say this while vibration is on.
const VIBRATION_ON: u8 = 0x38;

/// Readings at one unit of gravity, and at one degree per second.
const ACCEL_PER_G: f32 = 32767.0 / 8.0;
const GYRO_PER_DEGREE: f32 = 32767.0 / (34.8 * 180.0 / PI);

/// From the first to the last bit in its own report.
const BUTTONS: [Buttons; 21] = [
    Buttons::B,
    Buttons::A,
    Buttons::Y,
    Buttons::X,
    Buttons::R,
    Buttons::ZR,
    Buttons::PLUS,
    Buttons::RIGHT_STICK,
    Buttons::DOWN,
    Buttons::RIGHT,
    Buttons::LEFT,
    Buttons::UP,
    Buttons::L,
    Buttons::ZL,
    Buttons::MINUS,
    Buttons::LEFT_STICK,
    Buttons::HOME,
    Buttons::CAPTURE,
    Buttons::GR,
    Buttons::GL,
    Buttons::C,
];

/// `time` is when the motion was measured, in microseconds.
pub fn common(state: &State, time: u32) -> Report {
    let mut report = [0; _];
    report[0] = COMMON;
    report[1..5].copy_from_slice(&state.motion.clock.to_le_bytes());
    report[5..9].copy_from_slice(&state.buttons.0.to_le_bytes());
    report[11..14].copy_from_slice(&sticks::encode(state.left_stick));
    report[14..17].copy_from_slice(&sticks::encode(state.right_stick));
    report[0x2B..0x2F].copy_from_slice(&time.to_le_bytes());
    let axes = |values: [f32; 3], scale: f32| {
        flat(values).map(|v| ((v * scale).round() as i16).to_le_bytes())
    };
    let accel = axes(state.motion.accel, ACCEL_PER_G);
    let gyro = axes(state.motion.gyro, GYRO_PER_DEGREE);
    report[0x31..0x37].copy_from_slice(accel.as_flattened());
    report[0x37..0x3D].copy_from_slice(gyro.as_flattened());
    report
}

/// The sensor sits flat: its Y axis points away from the player and Z up.
pub fn flat([x, y, z]: [f32; 3]) -> [f32; 3] {
    [x, -z, y]
}

/// `motion` is missing when there is no new measurement.
pub fn pro(sequence: u8, state: &State, motion: Option<Packed>) -> Report {
    let held = BUTTONS.iter().enumerate();
    let held = held.filter(|(_, button)| state.buttons.contains(**button));
    let [a, b, c, _] = held.fold(0u32, |all, (i, _)| all | 1 << i).to_le_bytes();

    let mut report = [0; _];
    report[..6].copy_from_slice(&[PRO, sequence, BATTERY_FULL, a, b, c]);
    report[6..9].copy_from_slice(&sticks::encode(state.left_stick));
    report[9..12].copy_from_slice(&sticks::encode(state.right_stick));
    report[12] = VIBRATION_ON;
    if let Some(motion) = motion {
        report[15] = motion.len() as u8;
        report[16..16 + motion.len()].copy_from_slice(&motion);
    }
    report
}

/// Describes the reports of a real one: 5, 9 and, for vibration, 2.
#[rustfmt::skip]
pub const DESCRIPTOR: &[u8] = &[
    0x05, 0x01, 0x09, 0x05, 0xA1, 0x01,
    0x85, COMMON, 0x05, 0xFF, 0x09, 0x01, 0x15, 0x00, 0x26, 0xFF, 0x00,
    0x95, 0x3F, 0x75, 0x08, 0x81, 0x02,
    0x85, PRO, 0x09, 0x01, 0x95, 0x02, 0x81, 0x02,
    0x05, 0x09, 0x19, 0x01, 0x29, 0x15, 0x25, 0x01, 0x95, 0x15, 0x75, 0x01, 0x81, 0x02,
    0x95, 0x01, 0x75, 0x03, 0x81, 0x03,
    0x05, 0x01, 0x09, 0x01, 0xA1, 0x00,
    0x09, 0x30, 0x09, 0x31, 0x09, 0x33, 0x09, 0x35,
    0x26, 0xFF, 0x0F, 0x95, 0x04, 0x75, 0x0C, 0x81, 0x02,
    0xC0,
    0x05, 0xFF, 0x09, 0x02, 0x26, 0xFF, 0x00, 0x95, 0x34, 0x75, 0x08, 0x81, 0x02,
    0x85, 0x02, 0x09, 0x01, 0x95, 0x3F, 0x91, 0x02,
    0xC0,
];

#[cfg(test)]
#[path = "../../../tests/gamepad/switch2/report.rs"]
mod tests;
