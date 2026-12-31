//! Virtual gamepads that games see instead of the real controller.

mod effects;
mod feedback;
mod flash;
mod playstation;
mod sticks;
mod switch;
mod switch2;
mod uhid;
mod xbox;

use std::io;

use crate::controller::State;
use crate::named::Named;
use crate::protocol::vibration::{Rumble, Vibration};
use crate::settings::Setting;
use crate::uinput;
use crate::usb::port;
use playstation::{DualSense, DualShock4, PlayStation, WiredDualSense};
use switch::SwitchPro;
use switch2::Switch2Pro;
use xbox::XboxPad;

pub trait Gamepad {
    fn update(&mut self, state: &State) -> io::Result<()>;
}

impl Gamepad for Box<dyn Gamepad> {
    fn update(&mut self, state: &State) -> io::Result<()> {
        (**self).update(state)
    }
}

/// Which gamepad games see. The numbers are part of the address of each gamepad,
/// so they must not change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Has a gyroscope.
    #[default]
    Ps5 = 0,
    /// The same one with its sound card, which some games use for detailed
    /// vibration.
    Ps5Haptics = 5,
    /// Has a gyroscope. For games that do not know the PS5 one.
    Ps4 = 2,
    /// The most compatible one.
    Xbox360 = 1,
    XboxOne = 3,
    /// The Pro Controller of the first Switch. Has a gyroscope, and buttons keep
    /// their letters instead of their positions.
    Switch = 4,
    /// The same for the Switch 2, with GL, GR and C. Few games know it yet.
    Switch2 = 6,
}

impl Mode {
    /// Fails if this user may not create that kind of gamepad.
    pub fn check(self) -> io::Result<()> {
        match self {
            Self::Ps5 | Self::Ps4 | Self::Switch => uhid::open().map(drop),
            Self::Ps5Haptics | Self::Switch2 => port::open().map(drop),
            Self::Xbox360 | Self::XboxOne => uinput::builder().map(drop),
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
            Self::Ps5Haptics => "PS5 with haptics",
            Self::Ps4 => "PS4",
            Self::Xbox360 => "Xbox 360",
            Self::XboxOne => "Xbox One",
            Self::Switch => "Switch",
            Self::Switch2 => "Switch 2",
        }
    }
}

impl Named for Mode {
    const VALUES: &[(Self, &str)] = &[
        (Self::Ps5, "ps5"),
        (Self::Ps5Haptics, "ps5haptics"),
        (Self::Ps4, "ps4"),
        (Self::Xbox360, "xbox"),
        (Self::XboxOne, "xboxone"),
        (Self::Switch, "switch"),
        (Self::Switch2, "switch2"),
    ];
}

impl Setting for Mode {
    const KEY: &str = "mode";
}

/// Creates a gamepad that calls `on_vibration` when a game changes the vibration.
pub fn create(
    mode: Mode,
    player: usize,
    on_vibration: impl Fn(Vibration) + Send + 'static,
) -> io::Result<Box<dyn Gamepad>> {
    Ok(match mode {
        Mode::Ps5 => Box::new(PlayStation::<DualSense>::new(player, same(on_vibration))?),
        Mode::Ps5Haptics => Box::new(WiredDualSense::new(player, on_vibration)?),
        Mode::Ps4 => Box::new(PlayStation::<DualShock4>::new(player, same(on_vibration))?),
        Mode::Xbox360 => Box::new(XboxPad::new(&xbox::XBOX_360, same(on_vibration))?),
        Mode::XboxOne => Box::new(XboxPad::new(&xbox::XBOX_ONE, same(on_vibration))?),
        Mode::Switch => Box::new(SwitchPro::new(player, same(on_vibration))?),
        Mode::Switch2 => Box::new(Switch2Pro::new(player, on_vibration)?),
    })
}

/// For gamepads that do not tell one side from the other.
fn same(on_vibration: impl Fn(Vibration) + Send + 'static) -> impl Fn(Rumble) + Send + 'static {
    move |rumble| on_vibration(rumble.into())
}
