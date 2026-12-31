//! A PS5 gamepad (DualSense) connected over USB, as the kernel's
//! `hid-playstation` driver and games expect it.

mod report;

use std::io;

use super::Gamepad;
use super::uhid::{Firmware, Identity, VirtualHid};
use crate::controller::State;
use crate::protocol::vibration::Rumble;

pub struct DualSense {
    device: VirtualHid,
    sequence: u8,
    /// The clock of the motion sensors.
    ticks: u32,
    last: Option<State>,
}

/// Games multiply speed by time, so a long gap would make them turn too far. It
/// also happens when the other half of a Joy-Con pair takes over.
const LONGEST_GAP_MS: u32 = 100;

impl DualSense {
    /// Calls `on_rumble` whenever a game changes the vibration.
    pub fn new(player: usize, on_rumble: impl Fn(Rumble) + Send + 'static) -> io::Result<Self> {
        let identity = Identity {
            name: "Sony Interactive Entertainment DualSense Wireless Controller",
            vendor: 0x054C,
            product: 0x0CE6,
            version: 0x0100,
            descriptor: report::DESCRIPTOR,
        };
        let firmware = DualSenseFirmware {
            player: player as u8,
            on_rumble,
            rumble: Rumble::default(),
        };
        Ok(Self {
            device: VirtualHid::new(&identity, firmware)?,
            sequence: 0,
            ticks: 0,
            last: None,
        })
    }
}

impl Gamepad for DualSense {
    fn update(&mut self, state: &State) -> io::Result<()> {
        if self.last.as_ref() == Some(state) {
            return Ok(());
        }
        let clock = state.motion.clock;
        let gap = self.last.map_or(0, |l| clock.wrapping_sub(l.motion.clock));
        let ticks = gap.min(LONGEST_GAP_MS) * report::TICKS_PER_MS;
        self.ticks = self.ticks.wrapping_add(ticks);
        self.device
            .send(&report::input(state, self.sequence, self.ticks))?;
        self.sequence = self.sequence.wrapping_add(1);
        self.last = Some(*state);
        Ok(())
    }
}

struct DualSenseFirmware<F> {
    player: u8,
    on_rumble: F,
    rumble: Rumble,
}

impl<F: Fn(Rumble) + Send + 'static> Firmware for DualSenseFirmware<F> {
    fn feature(&self, id: u8) -> Option<Vec<u8>> {
        match id {
            report::CALIBRATION => Some(report::calibration()),
            report::PAIRING => Some(report::pairing(self.player)),
            report::VERSION => Some(report::version()),
            _ => None,
        }
    }

    fn output(&mut self, data: &[u8]) {
        if let Some(rumble) = report::rumble(data)
            && rumble != self.rumble
        {
            self.rumble = rumble;
            (self.on_rumble)(rumble);
        }
    }
}

#[cfg(test)]
#[path = "../../tests/gamepad/dualsense.rs"]
mod tests;
