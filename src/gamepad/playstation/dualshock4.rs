//! The reports of a PS4 gamepad, byte by byte.
//!
//! The kernel's `hid-playstation.c` documents most of them.

use super::{
    Kind, REPORT_SIZE, Report, SONY, TOUCH_NONE, buttons, calibration, motion, motors, pairing,
    sticks, triggers,
};
use crate::controller::State;
use crate::gamepad::Mode;
use crate::gamepad::uhid::Identity;
use crate::protocol::vibration::Rumble;

const INPUT: u8 = 0x01;
const OUTPUT: u8 = 0x05;
const CALIBRATION: u8 = 0x02;
const PAIRING: u8 = 0x12;
const VERSION: u8 = 0xA3;

/// Describes the reports above to the HID layer.
#[rustfmt::skip]
const DESCRIPTOR: &[u8] = &[
    0x05, 0x01, 0x09, 0x05, 0xA1, 0x01,
    0x85, INPUT,
    // Sticks: X, Y, Z, Rz
    0x09, 0x30, 0x09, 0x31, 0x09, 0x32, 0x09, 0x35,
    0x15, 0x00, 0x26, 0xFF, 0x00, 0x75, 0x08, 0x95, 0x04, 0x81, 0x02,
    // D-pad
    0x09, 0x39, 0x15, 0x00, 0x25, 0x07, 0x35, 0x00, 0x46, 0x3B, 0x01,
    0x65, 0x14, 0x75, 0x04, 0x95, 0x01, 0x81, 0x42, 0x65, 0x00,
    // 14 buttons
    0x05, 0x09, 0x19, 0x01, 0x29, 0x0E, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x0E,
    0x81, 0x02,
    // Sequence number
    0x06, 0x00, 0xFF, 0x09, 0x20, 0x75, 0x06, 0x95, 0x01, 0x25, 0x3F, 0x81, 0x02,
    // Triggers: Rx, Ry
    0x05, 0x01, 0x09, 0x33, 0x09, 0x34, 0x26, 0xFF, 0x00, 0x75, 0x08, 0x95, 0x02, 0x81, 0x02,
    // Motion, battery and touchpad
    0x06, 0x00, 0xFF, 0x09, 0x21, 0x95, 0x36, 0x81, 0x02,
    // Vibration and lights
    0x85, OUTPUT, 0x09, 0x22, 0x95, 0x1F, 0x91, 0x02,
    // Feature reports
    0x85, CALIBRATION, 0x09, 0x24, 0x95, 0x24, 0xB1, 0x02,
    0x85, PAIRING, 0x09, 0x25, 0x95, 0x0F, 0xB1, 0x02,
    0x85, VERSION, 0x09, 0x26, 0x95, 0x30, 0xB1, 0x02,
    0xC0,
];

/// Full, and connected to a cable.
const BATTERY_FULL: u8 = 0x1B;

pub enum DualShock4 {}

impl Kind for DualShock4 {
    const MODE: Mode = Mode::Ps4;
    const IDENTITY: Identity<'static> = Identity {
        name: "Sony Interactive Entertainment Wireless Controller",
        vendor: SONY,
        product: 0x09CC,
        version: 0x0100,
        descriptor: DESCRIPTOR,
    };

    fn input(state: &State, sequence: u8, micros: u32) -> Report {
        let mut report = [0; REPORT_SIZE];
        report[0] = INPUT;
        report[1..5].copy_from_slice(&sticks(state));
        let [low, middle, high, _] = buttons(state.buttons).to_le_bytes();
        report[5..8].copy_from_slice(&[low, middle, high | sequence << 2]);
        report[8..10].copy_from_slice(&triggers(state.buttons));
        // The sensor clock ticks every 16/3 microseconds.
        let ticks = u64::from(micros) * 3 / 16;
        report[10..12].copy_from_slice(&(ticks as u16).to_le_bytes());
        report[13..25].copy_from_slice(&motion(&state.motion));
        report[30] = BATTERY_FULL;
        // One touch report, without any finger.
        report[33] = 1;
        report[35] = TOUCH_NONE;
        report[39] = TOUCH_NONE;
        report
    }

    fn feature(id: u8, address: [u8; 6]) -> Option<Vec<u8>> {
        match id {
            CALIBRATION => Some(calibration(id, 37)),
            PAIRING => Some(pairing(id, address, 16)),
            VERSION => Some(version()),
            _ => None,
        }
    }

    fn rumble(report: &[u8]) -> Option<Rumble> {
        const ENABLE: u8 = 0x01;
        match *report {
            // Without the flag, it is only about the lights.
            [OUTPUT, flags, _, _, weak, strong, ..] if flags & ENABLE != 0 => {
                Some(motors(strong, weak))
            }
            _ => None,
        }
    }
}

fn version() -> Vec<u8> {
    let mut report = vec![0; 49];
    report[0] = VERSION;
    let number = 0x0100u16.to_le_bytes();
    report[35..37].copy_from_slice(&number);
    report[41..43].copy_from_slice(&number);
    report
}

#[cfg(test)]
#[path = "../../../tests/gamepad/playstation/dualshock4.rs"]
mod tests;
