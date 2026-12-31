//! What USB gamepads have in common.

/// Kinds of request to a HID interface.
pub const TO_HOST: u8 = 0xA1;
pub const TO_DEVICE: u8 = 0x21;

pub const GET_REPORT: u8 = 0x01;
pub const SET_REPORT: u8 = 0x09;
pub const SET_IDLE: u8 = 0x0A;

/// A kind of report.
pub const FEATURE: u8 = 3;

const INTERFACE: u8 = 4;
const ENDPOINT: u8 = 5;
const HID: u8 = 0x21;
const HID_REPORT: u8 = 0x22;
const INTERRUPT: u8 = 3;
const REPORT_SIZE: usize = 64;
pub type Report = [u8; REPORT_SIZE];

/// Describes an interface with one endpoint for each direction. `report` describes
/// its reports.
pub fn interface(number: u8, report: &[u8], [input, output]: [u8; 2], interval: u8) -> Vec<u8> {
    let [low, high] = (report.len() as u16).to_le_bytes();
    let endpoint = |address| {
        [
            7,
            ENDPOINT,
            address,
            INTERRUPT,
            REPORT_SIZE as u8,
            0,
            interval,
        ]
    };
    [
        &[9, INTERFACE, number, 0, 2, 3, 0, 0, 0][..],
        &[9, HID, 0x11, 0x01, 0, 1, HID_REPORT, low, high],
        &endpoint(input),
        &endpoint(output),
    ]
    .concat()
}

#[cfg(test)]
#[path = "../../tests/usb/hid.rs"]
mod tests;
