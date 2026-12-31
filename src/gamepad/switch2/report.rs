//! What a Switch 2 Pro Controller sends over USB, byte by byte. Programs choose
//! between two reports.

use std::f32::consts::PI;

use super::orientation::Packed;
use crate::controller::State;
use crate::gamepad::sticks;
use crate::protocol::buttons::Buttons;
use padguin_usb::hid::Report;
use padguin_usb::model::switch2::{COMMON, PRO};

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

#[cfg(test)]
#[path = "../../../tests/gamepad/switch2/report.rs"]
mod tests;
