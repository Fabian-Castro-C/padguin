//! A Switch 2 Pro Controller on a USB cable.
//!
//! It leaves out the headset, so that no sound card appears.

use crate::control::{Descriptors, configuration, device};
use crate::hid;

const NINTENDO: u16 = 0x057E;
const PRODUCT: u16 = 0x2069;
const RELEASE: u16 = 0x0200;
/// Says that interfaces come in groups.
const MISCELLANEOUS: [u8; 3] = [0xEF, 2, 1];

pub const REPORTS_IN: u8 = 0x81;
pub const REPORTS_OUT: u8 = 0x01;
pub const COMMANDS_IN: u8 = 0x82;
pub const COMMANDS_OUT: u8 = 0x02;

/// The one that all Switch 2 controllers have, and also the one that ours send over
/// Bluetooth.
pub const COMMON: u8 = 0x05;
/// The one that only this controller has.
pub const PRO: u8 = 0x09;

pub fn descriptors() -> Descriptors {
    let reports = [REPORTS_IN, REPORTS_OUT];
    Descriptors {
        device: device(MISCELLANEOUS, [NINTENDO, PRODUCT, RELEASE], [1, 2, 3]),
        configuration: configuration(
            2,
            &[
                &[8, 11, 0, 1, 3, 0, 0, 0],
                &hid::interface(0, DESCRIPTOR, reports, 4),
                &[8, 11, 1, 1, 0xFF, 0, 0, 0],
                &COMMANDS,
            ],
        ),
        strings: ["Nintendo", "Switch 2 Pro Controller", "00"]
            .map(Into::into)
            .into(),
        report: DESCRIPTOR,
    }
}

/// Interface 1: drivers ask and set things here.
#[rustfmt::skip]
const COMMANDS: [u8; 23] = [
    9, 4, 1, 0, 2, 0xFF, 0, 0, 0,
    7, 5, COMMANDS_OUT, 2, 64, 0, 0,
    7, 5, COMMANDS_IN, 2, 64, 0, 0,
];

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
#[path = "../../tests/model/switch2.rs"]
mod tests;
