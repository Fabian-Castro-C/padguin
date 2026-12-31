//! Which gamepads this user may create.

use crate::commands::INSTALL;
use crate::gamepad::Mode;
use crate::named::Named;

/// Falls back to a gamepad that works. Asked again every time, because access can
/// arrive a moment after Padguin starts with the session.
pub fn usable(mode: Mode) -> Mode {
    let Err(e) = mode.check() else {
        return mode;
    };
    println!("No {} gamepads: {e}. {INSTALL}\n", mode.label());
    // If nothing works, creating it says why.
    instead_of(|mode| mode.check().is_ok()).unwrap_or(mode)
}

/// The most compatible one that works.
fn instead_of(works: impl Fn(Mode) -> bool) -> Option<Mode> {
    let all = Mode::VALUES.iter().map(|&(mode, _)| mode);
    [Mode::Xbox360].into_iter().chain(all).find(|&m| works(m))
}

#[cfg(test)]
#[path = "../../../tests/commands/run/modes.rs"]
mod tests;
