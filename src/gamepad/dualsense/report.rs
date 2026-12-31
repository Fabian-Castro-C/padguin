//! The reports of a DualSense, byte by byte.
//!
//! The kernel's `hid-playstation.c` documents most of them.

use crate::controller::State;
use crate::protocol::buttons::Buttons;
use crate::protocol::motion::Motion;
use crate::protocol::vibration::Rumble;

const INPUT: u8 = 0x01;
const OUTPUT: u8 = 0x02;
pub const CALIBRATION: u8 = 0x05;
pub const PAIRING: u8 = 0x09;
pub const VERSION: u8 = 0x20;

const INPUT_SIZE: usize = 64;

/// Describes the reports above to the HID layer.
#[rustfmt::skip]
pub const DESCRIPTOR: &[u8] = &[
    0x05, 0x01, 0x09, 0x05, 0xA1, 0x01, // Gamepad
    0x85, INPUT,
    // Sticks, then triggers: X, Y, Z, Rz, Rx, Ry
    0x09, 0x30, 0x09, 0x31, 0x09, 0x32, 0x09, 0x35, 0x09, 0x33, 0x09, 0x34,
    0x15, 0x00, 0x26, 0xFF, 0x00, 0x75, 0x08, 0x95, 0x06, 0x81, 0x02,
    // Sequence number
    0x06, 0x00, 0xFF, 0x09, 0x20, 0x95, 0x01, 0x81, 0x02,
    // D-pad
    0x05, 0x01, 0x09, 0x39, 0x15, 0x00, 0x25, 0x07, 0x35, 0x00, 0x46, 0x3B, 0x01,
    0x65, 0x14, 0x75, 0x04, 0x95, 0x01, 0x81, 0x42, 0x65, 0x00,
    // 15 buttons
    0x05, 0x09, 0x19, 0x01, 0x29, 0x0F, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x0F,
    0x81, 0x02,
    // 13 bits to fill the bytes, then motion, touchpad and battery
    0x06, 0x00, 0xFF, 0x09, 0x21, 0x95, 0x0D, 0x81, 0x02,
    0x09, 0x22, 0x26, 0xFF, 0x00, 0x75, 0x08, 0x95, 0x34, 0x81, 0x02,
    // Vibration and lights
    0x85, OUTPUT, 0x09, 0x23, 0x95, 0x2F, 0x91, 0x02,
    // Feature reports
    0x85, CALIBRATION, 0x09, 0x33, 0x95, 0x28, 0xB1, 0x02,
    0x85, PAIRING, 0x09, 0x24, 0x95, 0x13, 0xB1, 0x02,
    0x85, VERSION, 0x09, 0x26, 0x95, 0x3F, 0xB1, 0x02,
    0xC0,
];

/// Bit in the button bytes, starting after the d-pad, and what presses it.
/// Buttons go by position: the bottom one is B on a Nintendo controller.
const BUTTONS: [(u32, Buttons); 15] = [
    (4, Buttons::Y),            // Square
    (5, Buttons::B),            // Cross
    (6, Buttons::A),            // Circle
    (7, Buttons::X),            // Triangle
    (8, Buttons::L),            // L1
    (9, Buttons::R),            // R1
    (10, Buttons::ZL),          // L2
    (11, Buttons::ZR),          // R2
    (12, Buttons::MINUS),       // Create
    (13, Buttons::PLUS),        // Options
    (14, Buttons::LEFT_STICK),  // L3
    (15, Buttons::RIGHT_STICK), // R3
    (16, Buttons::HOME),        // PS
    (17, Buttons::CAPTURE),     // Touchpad
    (18, Buttons::C),           // Mute
];

/// D-pad values, clockwise from up, by vertical and horizontal direction.
const DPAD: [[u32; 3]; 3] = [[7, 0, 1], [6, DPAD_CENTERED, 2], [5, 4, 3]];
const DPAD_CENTERED: u32 = 8;

const TOUCH_NONE: u8 = 0x80;
const BATTERY_FULL: u8 = 0x2A;

/// Nominal scales of the real sensors. [`calibration`] states the same ones.
const GYRO_TEST_SPEED: i16 = 540;
const GYRO_AT_TEST_SPEED: i16 = 8847;
const ACCEL_PER_G: i16 = 8192;
/// The sensor clock ticks three times per microsecond.
pub const TICKS_PER_MS: u32 = 3000;

pub fn input(state: &State, sequence: u8, ticks: u32) -> [u8; INPUT_SIZE] {
    let held = |button| state.buttons.contains(button);
    let trigger = |button| if held(button) { 0xFF } else { 0 };
    let mut report = [0; INPUT_SIZE];
    report[0] = INPUT;
    report[1..8].copy_from_slice(&[
        stick(state.left_stick.x),
        stick(-state.left_stick.y),
        stick(state.right_stick.x),
        stick(-state.right_stick.y),
        trigger(Buttons::ZL),
        trigger(Buttons::ZR),
        sequence,
    ]);
    report[8..12].copy_from_slice(&buttons(state.buttons).to_le_bytes());
    report[16..28].copy_from_slice(&motion(&state.motion));
    report[28..32].copy_from_slice(&ticks.to_le_bytes());
    report[33] = TOUCH_NONE;
    report[37] = TOUCH_NONE;
    report[53] = BATTERY_FULL;
    report
}

fn stick(value: f32) -> u8 {
    (128.0 + value * 127.5).clamp(0.0, 255.0) as u8
}

fn buttons(held: Buttons) -> u32 {
    // 0, 1 or 2: the first one, neither or both, the second one.
    let direction =
        |first, second| 1 + usize::from(held.contains(second)) - usize::from(held.contains(first));
    let dpad =
        DPAD[direction(Buttons::UP, Buttons::DOWN)][direction(Buttons::LEFT, Buttons::RIGHT)];
    BUTTONS
        .iter()
        .filter(|(_, button)| held.contains(*button))
        .fold(dpad, |bits, (bit, _)| bits | 1 << bit)
}

fn motion(motion: &Motion) -> [u8; 12] {
    let gyro_scale = f32::from(GYRO_AT_TEST_SPEED) / f32::from(GYRO_TEST_SPEED);
    // `as` saturates, which is what a real sensor does too.
    let gyro = motion.gyro.map(|v| (v * gyro_scale).round() as i16);
    let accel = motion
        .accel
        .map(|v| (v * f32::from(ACCEL_PER_G)).round() as i16);

    let mut bytes = [0; 12];
    let (chunks, _) = bytes.as_chunks_mut();
    for (chunk, value) in chunks.iter_mut().zip(gyro.into_iter().chain(accel)) {
        *chunk = value.to_le_bytes();
    }
    bytes
}

/// Says how readings relate to real movement.
pub fn calibration() -> Vec<u8> {
    let (speed, gyro, g) = (GYRO_TEST_SPEED, GYRO_AT_TEST_SPEED, ACCEL_PER_G);
    let mut report = vec![CALIBRATION];
    let bias = [0; 3];
    let gyro = [gyro, -gyro, gyro, -gyro, gyro, -gyro, speed, speed];
    let accel = [g, -g, g, -g, g, -g];
    report.extend(
        bias.iter()
            .chain(&gyro)
            .chain(&accel)
            .flat_map(|v: &i16| v.to_le_bytes()),
    );
    report.resize(41, 0);
    report
}

/// Holds the gamepad's address, by which the system tells them apart. It stays
/// the same for each player, so that Steam remembers their settings.
pub fn pairing(player: u8) -> Vec<u8> {
    // Little-endian. The 2 marks it as made up rather than assigned.
    let mut report = vec![PAIRING, player, 0, 0x32, 0x57, 0x53, 0x02];
    report.resize(20, 0);
    report
}

pub fn version() -> Vec<u8> {
    let mut report = vec![0; 64];
    report[0] = VERSION;
    // From 2.24 on, vibration has its own flag and full strength.
    report[44..46].copy_from_slice(&0x0224u16.to_le_bytes());
    report
}

/// Reads the vibration from an output report. `None` if it is another report.
pub fn rumble(report: &[u8]) -> Option<Rumble> {
    const ENABLE: u8 = 0x01;
    const ENABLE_V2: u8 = 0x04;
    let [OUTPUT, flags, _, weak, strong, ..] = *report else {
        return None;
    };
    let flags_v2 = report.get(39)?;
    // Without either flag the motors stop. SDL relies on it.
    if flags & ENABLE == 0 && flags_v2 & ENABLE_V2 == 0 {
        return Some(Rumble::default());
    }
    let level = |byte: u8| u16::from(byte) * 0x101;
    Some(Rumble {
        strong: level(strong),
        weak: level(weak),
    })
}

#[cfg(test)]
#[path = "../../../tests/gamepad/dualsense/report.rs"]
mod tests;
