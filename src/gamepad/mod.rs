//! Virtual gamepads that games see instead of the real controller.

pub mod xbox;

use std::io;

use crate::controller::State;

pub trait Gamepad {
    fn update(&mut self, state: &State) -> io::Result<()>;
}
