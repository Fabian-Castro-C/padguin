//! Virtual gamepads that games see instead of the real controller.

mod dualsense;
mod effects;
mod feedback;
mod uhid;
mod watch;
mod xbox;

use std::io;

use crate::controller::State;
use crate::named::Named;
use crate::protocol::vibration::Rumble;
use crate::settings::Setting;

pub trait Gamepad {
    fn update(&mut self, state: &State) -> io::Result<()>;
}

impl Gamepad for Box<dyn Gamepad> {
    fn update(&mut self, state: &State) -> io::Result<()> {
        (**self).update(state)
    }
}

/// Which gamepad games see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Has a gyroscope.
    #[default]
    Ps5,
    /// The most compatible one.
    Xbox,
}

impl Mode {
    /// Fails if this user may not create that kind of gamepad.
    pub fn check(self) -> io::Result<()> {
        match self {
            Self::Ps5 => uhid::open().map(drop),
            Self::Xbox => Ok(()),
        }
    }

    /// The one after this, going around.
    pub fn next(self) -> Self {
        let modes = || Self::VALUES.iter().map(|&(mode, _)| mode);
        let mut after = modes().skip_while(|&mode| mode != self).skip(1);
        after.next().or_else(|| modes().next()).unwrap_or(self)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ps5 => "PS5",
            Self::Xbox => "Xbox",
        }
    }
}

impl Named for Mode {
    const VALUES: &[(Self, &str)] = &[(Self::Ps5, "ps5"), (Self::Xbox, "xbox")];
}

impl Setting for Mode {
    const KEY: &str = "mode";
}

/// Creates a gamepad that calls `on_rumble` when a game changes the vibration.
pub fn create(
    mode: Mode,
    player: usize,
    on_rumble: impl Fn(Rumble) + Send + 'static,
) -> io::Result<Box<dyn Gamepad>> {
    Ok(match mode {
        Mode::Ps5 => Box::new(dualsense::DualSense::new(player, on_rumble)?),
        Mode::Xbox => Box::new(xbox::XboxPad::new(on_rumble)?),
    })
}
