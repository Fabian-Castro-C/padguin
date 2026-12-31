//! Answers the commands that drivers send to a Switch 1 Pro Controller.

use std::sync::{Arc, Mutex, PoisonError};

use super::report::{
    Controls, RUMBLE, RUMBLE_AND_SUBCOMMAND, Report, SIZE, SUBCOMMAND_REPLY, USB_COMMAND,
    USB_REPLY, with_controls,
};
use super::{flash, rumble};
use crate::gamepad::uhid::Firmware;
use crate::protocol::vibration::Rumble;

const PRO_CONTROLLER: u8 = 3;

const USB_STATUS: u8 = 0x01;
const USB_HANDSHAKE: u8 = 0x02;
const USB_FASTER: u8 = 0x03;

const DEVICE_INFO: u8 = 0x02;
const READ_FLASH: u8 = 0x10;
/// An answer cannot hold more than this from the flash memory.
const LONGEST_READ: u8 = 0x1D;

pub struct SwitchFirmware<F> {
    address: [u8; 6],
    controls: Arc<Mutex<Controls>>,
    on_rumble: F,
    rumble: Rumble,
}

impl<F: Fn(Rumble) + Send + 'static> SwitchFirmware<F> {
    pub fn new(address: [u8; 6], controls: Arc<Mutex<Controls>>, on_rumble: F) -> Self {
        Self {
            address,
            controls,
            on_rumble,
            rumble: Rumble::default(),
        }
    }

    fn shake(&mut self, data: [u8; 8]) {
        let rumble = rumble::decode(data);
        if rumble != self.rumble {
            self.rumble = rumble;
            (self.on_rumble)(rumble);
        }
    }

    fn usb_reply(&self, command: u8) -> Option<Report> {
        let mut report = [0; SIZE];
        report[..2].copy_from_slice(&[USB_REPLY, command]);
        match command {
            USB_STATUS => {
                report[3] = PRO_CONTROLLER;
                let mut address = self.address;
                address.reverse();
                report[4..10].copy_from_slice(&address);
            }
            USB_HANDSHAKE | USB_FASTER => {}
            // The rest get no answer.
            _ => return None,
        }
        Some(report)
    }

    fn subcommand_reply(&self, sequence: u8, id: u8, arguments: &[u8]) -> Report {
        // The first byte says that it went well and what kind of data follows.
        let (status, data) = match (id, arguments) {
            (DEVICE_INFO, _) => {
                let (version, uses_colors) = ([4, 0x33], 1);
                let info = [version[0], version[1], PRO_CONTROLLER, 2];
                (0x82, [&info[..], &self.address, &[1, uses_colors]].concat())
            }
            (READ_FLASH, &[a, b, c, d, size, ..]) => {
                let size = size.min(LONGEST_READ);
                let data = flash::read(u32::from_le_bytes([a, b, c, d]), size);
                (0x90, [&[a, b, c, d, size][..], &data].concat())
            }
            _ => (0x80, Vec::new()),
        };
        let controls = self.controls.lock().unwrap_or_else(PoisonError::into_inner);
        let mut report = with_controls(SUBCOMMAND_REPLY, sequence, &controls);
        report[13..15].copy_from_slice(&[status, id]);
        report[15..15 + data.len()].copy_from_slice(&data);
        report
    }
}

impl<F: Fn(Rumble) + Send + 'static> Firmware for SwitchFirmware<F> {
    fn feature(&self, _id: u8) -> Option<Vec<u8>> {
        None
    }

    fn output(&mut self, report: &[u8]) -> Option<Vec<u8>> {
        let reply = match *report {
            [USB_COMMAND, command, ..] => self.usb_reply(command)?,
            [
                kind @ (RUMBLE | RUMBLE_AND_SUBCOMMAND),
                sequence,
                ref rest @ ..,
            ] => {
                let (&data, subcommand) = rest.split_first_chunk()?;
                self.shake(data);
                match *subcommand {
                    [id, ref arguments @ ..] if kind == RUMBLE_AND_SUBCOMMAND => {
                        self.subcommand_reply(sequence, id, arguments)
                    }
                    _ => return None,
                }
            }
            _ => return None,
        };
        Some(reply.to_vec())
    }
}

#[cfg(test)]
#[path = "../../../tests/gamepad/switch/firmware.rs"]
mod tests;
