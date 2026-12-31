//! A gamepad that emulators can follow too.

use std::io;

use super::Cemuhook;
use crate::controller::State;
use crate::event::PadId;
use crate::gamepad::Gamepad;

pub struct Shared<G> {
    gamepad: G,
    pad: PadId,
    cemuhook: Cemuhook,
}

impl<G> Shared<G> {
    pub(super) fn new(gamepad: G, pad: PadId, cemuhook: Cemuhook) -> Self {
        Self {
            gamepad,
            pad,
            cemuhook,
        }
    }
}

impl<G: Gamepad> Gamepad for Shared<G> {
    fn update(&mut self, state: &State) -> io::Result<()> {
        self.gamepad.update(state)?;
        self.cemuhook.moved(self.pad, state);
        Ok(())
    }
}

impl<G> Drop for Shared<G> {
    fn drop(&mut self) {
        self.cemuhook.left(self.pad);
    }
}
