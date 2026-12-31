//! Answers the commands that drivers send to a Switch 2 Pro Controller, and
//! understands its vibration.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use super::{flash, report};
use crate::protocol::vibration::{self, Vibration};
use crate::usb::Function;
use crate::usb::control::Setup;
use crate::usb::hid::{SET_IDLE, TO_DEVICE};

pub const REPORTS_IN: u8 = 0x81;
pub const REPORTS_OUT: u8 = 0x01;
pub const COMMANDS_IN: u8 = 0x82;
pub const COMMANDS_OUT: u8 = 0x02;

const REQUEST: u8 = 0x91;
const RESPONSE: u8 = 0x01;
/// Real ones say this when a command over USB goes well.
const DONE: u8 = 0xF8;

const FLASH: u8 = 0x02;
const READ_BLOCK: u8 = 0x01;
const BLOCK_SIZE: u8 = 0x40;
const READ: u8 = 0x04;
const LONGEST_READ: u8 = 0x50;

const SETUP: u8 = 0x03;
const SELECT_REPORT: u8 = 0x0A;

const VERSION: u8 = 0x10;
const GET_VERSION: u8 = 0x01;
/// Of the firmware, with the kind of controller, then of the Bluetooth and of the
/// sound processor.
const VERSIONS: [u8; 12] = [1, 0, 0, PRO_CONTROLLER, 0, 0, 0, 0, 1, 0, 0, 0];
const PRO_CONTROLLER: u8 = 2;

const VIBRATE: u8 = 0x02;

pub struct Firmware<F> {
    address: [u8; 6],
    /// The number of the report that the host wants.
    selected: Arc<AtomicU8>,
    on_vibration: F,
    vibration: Vibration,
}

impl<F: Fn(Vibration)> Firmware<F> {
    pub fn new(address: [u8; 6], selected: Arc<AtomicU8>, on_vibration: F) -> Self {
        Self {
            address,
            selected,
            on_vibration,
            vibration: Vibration::default(),
        }
    }

    fn answer(&self, command: &[u8]) -> Option<Vec<u8>> {
        let [
            id,
            REQUEST,
            transport,
            subcommand,
            _,
            _,
            _,
            _,
            ref data @ ..,
        ] = *command
        else {
            return None;
        };
        let contents = match (id, subcommand, data) {
            (FLASH, READ_BLOCK, &[_, _, _, _, a, b, c, d, ..]) => {
                self.read([a, b, c, d], BLOCK_SIZE)
            }
            (FLASH, READ, &[size, _, _, _, a, b, c, d, ..]) => {
                self.read([a, b, c, d], size.min(LONGEST_READ))
            }
            (SETUP, SELECT_REPORT, &[id @ (report::COMMON | report::PRO), ..]) => {
                self.selected.store(id, Ordering::Relaxed);
                Vec::new()
            }
            (VERSION, GET_VERSION, _) => VERSIONS.to_vec(),
            // The rest only change things that a virtual gamepad does not have.
            _ => Vec::new(),
        };
        let header = [id, RESPONSE, transport, subcommand, 0, DONE, 0, 0];
        Some([&header[..], &contents].concat())
    }

    fn read(&self, address: [u8; 4], size: u8) -> Vec<u8> {
        let data = flash::read(self.address, u32::from_le_bytes(address), size);
        [&[size, 0, 0, 0][..], &address, &data].concat()
    }

    fn vibrate(&mut self, packet: &[u8]) {
        let Some(vibration) = vibration::decode(packet) else {
            return;
        };
        if vibration != self.vibration {
            self.vibration = vibration;
            (self.on_vibration)(vibration);
        }
    }
}

impl<F: Fn(Vibration) + Send + 'static> Function for Firmware<F> {
    fn request(&mut self, setup: &Setup, _data: &[u8]) -> Option<Vec<u8>> {
        // Reports go through endpoints of their own.
        ((setup.kind, setup.request) == (TO_DEVICE, SET_IDLE)).then(Vec::new)
    }

    fn receive(&mut self, endpoint: u8, data: &[u8]) -> Option<(u8, Vec<u8>)> {
        match (endpoint, data) {
            (COMMANDS_OUT, _) => return Some((COMMANDS_IN, self.answer(data)?)),
            (REPORTS_OUT, [VIBRATE, packet @ ..]) => self.vibrate(packet),
            _ => {}
        }
        None
    }
}

#[cfg(test)]
#[path = "../../../tests/gamepad/switch2/firmware.rs"]
mod tests;
