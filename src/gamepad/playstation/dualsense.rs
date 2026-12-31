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
use padguin_usb::model::dualsense::{
    CALIBRATION, DESCRIPTOR, INPUT, OUTPUT, PAIRING, PRODUCT, VERSION,
};

const MUTE: u32 = 1 << 18;
const BATTERY_FULL: u8 = 0x2A;

pub enum DualSense {}

impl Kind for DualSense {
    const MODE: Mode = Mode::Ps5;
    const IDENTITY: Identity<'static> = Identity {
        name: "Sony Interactive Entertainment DualSense Wireless Controller",
        vendor: SONY,
        product: PRODUCT as u32,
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
