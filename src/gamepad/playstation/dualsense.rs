//! The reports of a PS5 gamepad, byte by byte.
//!
//! The kernel's `hid-playstation.c` documents most of them.

use super::{
    Kind, REPORT_SIZE, Report, SONY, TOUCH_NONE, buttons, calibration, motion, motors, pairing,
    sticks, triggers,
};
use crate::controller::State;
use crate::gamepad::Mode;
use crate::gamepad::uhid::Identity;
use crate::protocol::buttons::Buttons;
use crate::protocol::vibration::Rumble;

const INPUT: u8 = 0x01;
const OUTPUT: u8 = 0x02;
const CALIBRATION: u8 = 0x05;
const PAIRING: u8 = 0x09;
const VERSION: u8 = 0x20;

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

const MUTE: u32 = 1 << 18;
const BATTERY_FULL: u8 = 0x2A;

pub enum DualSense {}

impl Kind for DualSense {
    const MODE: Mode = Mode::Ps5;
    const IDENTITY: Identity<'static> = Identity {
        name: "Sony Interactive Entertainment DualSense Wireless Controller",
        vendor: SONY,
        product: 0x0CE6,
        version: 0x0100,
        descriptor: DESCRIPTOR,
    };

    fn input(state: &State, sequence: u8, micros: u32) -> Report {
        let mut report = [0; REPORT_SIZE];
        report[0] = INPUT;
        report[1..5].copy_from_slice(&sticks(state));
        report[5..7].copy_from_slice(&triggers(state.buttons));
        report[7] = sequence;
        let mute = u32::from(state.buttons.contains(Buttons::C)) * MUTE;
        report[8..12].copy_from_slice(&(buttons(state.buttons) | mute).to_le_bytes());
        report[16..28].copy_from_slice(&motion(&state.motion));
        // The sensor clock ticks three times per microsecond.
        report[28..32].copy_from_slice(&micros.wrapping_mul(3).to_le_bytes());
        report[33] = TOUCH_NONE;
        report[37] = TOUCH_NONE;
        report[53] = BATTERY_FULL;
        report
    }

    fn feature(id: u8, address: [u8; 6]) -> Option<Vec<u8>> {
        match id {
            CALIBRATION => Some(calibration(id, 41)),
            PAIRING => Some(pairing(id, address, 20)),
            VERSION => Some(version()),
            _ => None,
        }
    }

    fn rumble(report: &[u8]) -> Option<Rumble> {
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
        Some(motors(strong, weak))
    }
}

fn version() -> Vec<u8> {
    let mut report = vec![0; 64];
    report[0] = VERSION;
    // From 2.24 on, vibration has its own flag and full strength.
    report[44..46].copy_from_slice(&0x0224u16.to_le_bytes());
    report
}

#[cfg(test)]
#[path = "../../../tests/gamepad/playstation/dualsense.rs"]
mod tests;
