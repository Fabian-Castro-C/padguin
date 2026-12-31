//! A whole PS5 gamepad on a USB cable: the gamepad itself plus the sound card that
//! games use for detailed vibration.
//!
//! It leaves out the microphone, so that nothing records from it by mistake.

use std::io;

use super::dualsense::{DESCRIPTOR, DualSense};
use super::haptics::Haptics;
use super::{Kind, Reports, SONY};
use crate::controller::State;
use crate::gamepad::{Gamepad, Mode, uhid};
use crate::protocol::vibration::{Rumble, Vibration};
use crate::usb::control::{Descriptors, Setup, configuration};
use crate::usb::{Function, VirtualUsb};

const PRODUCT: u16 = 0x0CE6;

const SOUND_OUT: u8 = 0x01;
const REPORTS_OUT: u8 = 0x03;
const REPORTS_IN: u8 = 0x84;

const HID_INTERFACE: u16 = 3;
/// The volume control, in the interface that controls sound.
const VOLUME_UNIT: u16 = 0x0200;

const TO_HOST: u8 = 0xA1;
const TO_DEVICE: u8 = 0x21;

const GET_REPORT: u8 = 0x01;
const SET_REPORT: u8 = 0x09;
const SET_IDLE: u8 = 0x0A;
const FEATURE: u8 = 3;

const SET_CURRENT: u8 = 0x01;
const GET_CURRENT: u8 = 0x81;
const GET_MINIMUM: u8 = 0x82;
const GET_MAXIMUM: u8 = 0x83;
const GET_STEP: u8 = 0x84;
const MUTE: u8 = 1;
const VOLUME: u8 = 2;
/// In 1/256 of a decibel.
const QUIETEST: i16 = -100 * 256;
const VOLUME_STEP: i16 = 256;

pub struct WiredDualSense {
    device: VirtualUsb,
    reports: Reports<DualSense>,
}

impl WiredDualSense {
    /// Calls `on_vibration` whenever a game changes the vibration.
    pub fn new(
        player: usize,
        on_vibration: impl Fn(Vibration) + Send + 'static,
    ) -> io::Result<Self> {
        let function = Wired::new(uhid::address(Mode::Ps5Haptics, player), on_vibration);
        Ok(Self {
            device: VirtualUsb::new(descriptors(), function)?,
            reports: Reports::default(),
        })
    }
}

impl Gamepad for WiredDualSense {
    fn update(&mut self, state: &State) -> io::Result<()> {
        match self.reports.next(state) {
            Some(report) => self.device.update(REPORTS_IN, &report),
            None => Ok(()),
        }
    }
}

struct Wired<F> {
    address: [u8; 6],
    on_vibration: F,
    /// The simple vibration, which works like in any other gamepad.
    motors: Rumble,
    haptics: Haptics,
    /// The detailed vibration, from the sound.
    sound: Vibration,
    last: Vibration,
    volume: [u8; 2],
    mute: [u8; 1],
}

impl<F: Fn(Vibration)> Wired<F> {
    fn new(address: [u8; 6], on_vibration: F) -> Self {
        Self {
            address,
            on_vibration,
            motors: Rumble::default(),
            haptics: Haptics::default(),
            sound: Vibration::default(),
            last: Vibration::default(),
            volume: [0; 2],
            mute: [0],
        }
    }

    fn report(&mut self, report: &[u8]) {
        if let Some(motors) = DualSense::rumble(report) {
            self.motors = motors;
            self.vibrate();
        }
    }

    fn vibrate(&mut self) {
        let vibration = self.sound.max(self.motors.into());
        if vibration != self.last {
            self.last = vibration;
            (self.on_vibration)(vibration);
        }
    }

    /// Remembers the volume but ignores it: desktops lower it on their own, and
    /// games do not know. sw2pad has its own setting for the vibration.
    fn volume(&mut self, setup: &Setup, data: &[u8]) -> Option<Vec<u8>> {
        let [_, control] = setup.value.to_le_bytes();
        match (setup.kind, setup.request, control) {
            (TO_DEVICE, SET_CURRENT, VOLUME) => self.volume = data.try_into().ok()?,
            (TO_DEVICE, SET_CURRENT, MUTE) => self.mute = data.try_into().ok()?,
            (TO_HOST, GET_CURRENT, VOLUME) => return Some(self.volume.to_vec()),
            (TO_HOST, GET_CURRENT, MUTE) => return Some(self.mute.to_vec()),
            (TO_HOST, GET_MINIMUM, VOLUME) => return Some(QUIETEST.to_le_bytes().to_vec()),
            (TO_HOST, GET_MAXIMUM, VOLUME) => return Some(vec![0; 2]),
            (TO_HOST, GET_STEP, VOLUME) => return Some(VOLUME_STEP.to_le_bytes().to_vec()),
            _ => return None,
        }
        Some(Vec::new())
    }
}

impl<F: Fn(Vibration) + Send + 'static> Function for Wired<F> {
    fn request(&mut self, setup: &Setup, data: &[u8]) -> Option<Vec<u8>> {
        if setup.index == VOLUME_UNIT {
            return self.volume(setup, data);
        }
        if setup.index != HID_INTERFACE {
            return None;
        }
        let [id, kind] = setup.value.to_le_bytes();
        match (setup.kind, setup.request) {
            (TO_HOST, GET_REPORT) if kind == FEATURE => DualSense::feature(id, self.address),
            (TO_DEVICE, SET_REPORT) => {
                self.report(data);
                Some(Vec::new())
            }
            (TO_DEVICE, SET_IDLE) => Some(Vec::new()),
            _ => None,
        }
    }

    fn receive(&mut self, endpoint: u8, data: &[u8]) {
        match endpoint {
            SOUND_OUT => {
                if let Some(vibration) = self.haptics.listen(data) {
                    self.sound = vibration;
                    self.vibrate();
                }
            }
            REPORTS_OUT => self.report(data),
            _ => {}
        }
    }

    fn stream_ended(&mut self) {
        self.haptics = Haptics::default();
        self.sound = Vibration::default();
        self.vibrate();
    }
}

fn descriptors() -> Descriptors {
    let [vendor_low, vendor_high] = (SONY as u16).to_le_bytes();
    let [product_low, product_high] = PRODUCT.to_le_bytes();
    #[rustfmt::skip]
    let device = vec![
        18, 1, 0x00, 0x02, 0, 0, 0, 64,
        vendor_low, vendor_high, product_low, product_high,
        0x00, 0x01, 1, 2, 0, 1,
    ];
    let [size_low, size_high] = (DESCRIPTOR.len() as u16).to_le_bytes();
    Descriptors {
        device,
        configuration: configuration(
            4,
            &[
                &SOUND_CONTROL,
                &SOUND_STREAM,
                &NO_MICROPHONE,
                &[9, 4, HID_INTERFACE as u8, 0, 2, 3, 0, 0, 0],
                &[9, 0x21, 0x11, 0x01, 0, 1, 0x22, size_low, size_high],
                &[7, 5, REPORTS_IN, 3, 64, 0, 6],
                &[7, 5, REPORTS_OUT, 3, 64, 0, 6],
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

#[cfg(test)]
#[path = "../../../tests/gamepad/playstation/wired.rs"]
mod tests;
