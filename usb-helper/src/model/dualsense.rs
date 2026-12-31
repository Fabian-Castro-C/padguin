//! A PS5 gamepad on a USB cable: the gamepad itself plus the sound card that games
//! use for detailed vibration.
//!
//! It leaves out the microphone, so that nothing records from it by mistake.

use crate::control::{Descriptors, configuration, device};
use crate::hid;

const SONY: u16 = 0x054C;
pub const PRODUCT: u16 = 0x0CE6;
const RELEASE: u16 = 0x0100;

/// The numbers of its reports.
pub const INPUT: u8 = 0x01;
pub const OUTPUT: u8 = 0x02;
pub const CALIBRATION: u8 = 0x05;
pub const PAIRING: u8 = 0x09;
pub const VERSION: u8 = 0x20;

pub const SOUND_OUT: u8 = 0x01;
pub const REPORTS_OUT: u8 = 0x03;
pub const REPORTS_IN: u8 = 0x84;

pub const HID_INTERFACE: u16 = 3;

pub fn descriptors() -> Descriptors {
    let endpoints = [REPORTS_IN, REPORTS_OUT];
    Descriptors {
        device: device([0; 3], [SONY, PRODUCT, RELEASE], [1, 2, 0]),
        configuration: configuration(
            4,
            &[
                &SOUND_CONTROL,
                &SOUND_STREAM,
                &NO_MICROPHONE,
                &hid::interface(HID_INTERFACE as u8, DESCRIPTOR, endpoints, 6),
            ],
        ),
        strings: vec![
            "Sony Interactive Entertainment".into(),
            "DualSense Wireless Controller".into(),
        ],
        report: DESCRIPTOR,
    }
}

/// Interface 0: four channels go through a volume control to a loudspeaker.
#[rustfmt::skip]
const SOUND_CONTROL: [u8; 51] = [
    9, 4, 0, 0, 0, 1, 1, 0, 0,
    9, 0x24, 1, 0x00, 0x01, 42, 0, 1, 1,
    12, 0x24, 2, 1, 0x01, 0x01, 0, 4, 0x33, 0x00, 0, 0,
    12, 0x24, 6, 2, 1, 1, 0x03, 0, 0, 0, 0, 0,
    9, 0x24, 3, 3, 0x01, 0x03, 0, 2, 0,
];

/// Interface 1: off, or 48 000 frames per second of four 16-bit samples.
#[rustfmt::skip]
const SOUND_STREAM: [u8; 52] = [
    9, 4, 1, 0, 0, 1, 2, 0, 0,
    9, 4, 1, 1, 1, 1, 2, 0, 0,
    7, 0x24, 1, 1, 1, 0x01, 0x00,
    11, 0x24, 2, 1, 4, 2, 16, 1, 0x80, 0xBB, 0x00,
    9, 5, SOUND_OUT, 0x09, 0x88, 0x01, 4, 0, 0,
    7, 0x25, 1, 0, 0, 0, 0,
];

/// Interface 2 exists only so that the next one has the same number as in a real
/// gamepad.
const NO_MICROPHONE: [u8; 9] = [9, 4, 2, 0, 0, 1, 2, 0, 0];

/// Describes its reports to the HID layer.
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

#[cfg(test)]
#[path = "../../tests/model/dualsense.rs"]
mod tests;
