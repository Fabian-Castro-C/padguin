//! `padguin mode`, `vibration`, `cemuhook` and `autostart` without a value: say the
//! one in use, the way they take it.

use super::Result;
use crate::config::{Choices, Key};
use crate::gamepad::Mode;
use crate::named::Named;
use crate::request::Request;
use crate::{control, service, settings};

/// The gamepad for everyone who comes later.
pub fn mode() -> Result<()> {
    println!("{}", settings::load::<Mode>().name());
    Ok(())
}

/// A running game may have its own.
pub fn vibration() -> Result<()> {
    let level = match control::send(&Request::Status) {
        Ok(status) => status.vibration,
        Err(_) => Choices::read(None)?.vibration,
    };
    println!("{}", level.get());
    Ok(())
}

pub fn cemuhook() -> Result<()> {
    let value = Key::Cemuhook.value(&Choices::read(None)?);
    println!("{}", value.unwrap_or_default());
    Ok(())
}

pub fn autostart() -> Result<()> {
    let on = service::has_autostart();
    println!("{}", if on { "on" } else { "off" });
    Ok(())
}
