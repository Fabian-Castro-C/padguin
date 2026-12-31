//! A whole PS5 gamepad on a USB cable: the gamepad itself plus the sound card that
//! games use for detailed vibration.

use std::io;

use super::haptics::Haptics;
use super::{DualSense, Kind, Reports};
use crate::controller::State;
use crate::gamepad::{Gamepad, Mode, uhid};
use crate::protocol::vibration::{Rumble, Vibration};
use crate::usb::{Function, VirtualUsb};
use padguin_usb::control::Setup;
use padguin_usb::hid::{FEATURE, GET_REPORT, SET_IDLE, SET_REPORT, TO_DEVICE, TO_HOST};
use padguin_usb::model::Model;
use padguin_usb::model::dualsense::{HID_INTERFACE, REPORTS_IN, REPORTS_OUT, SOUND_OUT};

/// The volume control, in the interface that controls sound.
const VOLUME_UNIT: u16 = 0x0200;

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
            device: VirtualUsb::new(Model::DualSense, function)?,
            reports: Reports::default(),
        })
    }
}

impl Gamepad for WiredDualSense {
    fn update(&mut self, state: &State) -> io::Result<()> {
        match self.reports.next(state) {
            Some(report) => self.device.update(REPORTS_IN, vec![report]),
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
    /// games do not know. Padguin has its own setting for the vibration.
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

    fn receive(&mut self, endpoint: u8, data: &[u8]) -> Option<(u8, Vec<u8>)> {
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
        None
    }

    fn stream_ended(&mut self) {
        self.haptics = Haptics::default();
        self.sound = Vibration::default();
        self.vibrate();
    }
}

#[cfg(test)]
#[path = "../../../tests/gamepad/playstation/wired.rs"]
mod tests;
