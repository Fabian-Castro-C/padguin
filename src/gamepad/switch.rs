//! A Switch 1 Pro Controller connected over USB, as the kernel's `hid-nintendo`
//! driver and games expect it. Buttons keep their letters.

mod firmware;
mod flash;
mod report;
mod rumble;

use std::io;
use std::sync::{Arc, Mutex, PoisonError};

use super::uhid::{self, Identity, VirtualHid};
use super::{Gamepad, Mode};
use crate::controller::State;
use crate::protocol::vibration::Rumble;
use firmware::SwitchFirmware;
use report::Controls;

pub struct SwitchPro {
    device: VirtualHid,
    /// What the player holds. The answers to commands include it too.
    controls: Arc<Mutex<Controls>>,
    sequence: u8,
    last: Option<State>,
}

impl SwitchPro {
    /// Calls `on_rumble` whenever a game changes the vibration.
    pub fn new(player: usize, on_rumble: impl Fn(Rumble) + Send + 'static) -> io::Result<Self> {
        let identity = Identity {
            name: "Nintendo Co., Ltd. Pro Controller",
            vendor: 0x057E,
            product: 0x2009,
            version: 0x0210,
            descriptor: report::DESCRIPTOR,
        };
        let controls = Arc::new(Mutex::new(Controls::new(&State::default())));
        let address = uhid::address(Mode::Switch, player);
        let firmware = SwitchFirmware::new(address, controls.clone(), on_rumble);
        Ok(Self {
            device: VirtualHid::new(&identity, firmware)?,
            controls,
            sequence: 0,
            last: None,
        })
    }
}

impl Gamepad for SwitchPro {
    fn update(&mut self, state: &State) -> io::Result<()> {
        if self.last.as_ref() == Some(state) {
            return Ok(());
        }
        let controls = Controls::new(state);
        *self.controls.lock().unwrap_or_else(PoisonError::into_inner) = controls;
        let report = report::input(self.sequence, &controls, &state.motion);
        self.device.send(&report)?;
        self.sequence = self.sequence.wrapping_add(1);
        self.last = Some(*state);
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../tests/gamepad/switch.rs"]
mod tests;
