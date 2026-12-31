//! Who may ask for a link: whoever is sitting at the computer.
//!
//! Packages install this helper for everyone, and its privilege reaches the
//! whole Bluetooth adapter. The udev rules of Padguin already tell who is using
//! the computer, because only they get access to this device.

use std::fs::OpenOptions;
use std::io;
use std::path::Path;

const DEVICE: &str = "/dev/uhid";

pub fn check() -> io::Result<()> {
    check_with(Path::new(DEVICE))
}

/// Opening the device does nothing until someone writes to it. `CAP_NET_RAW` does
/// not help to open files, so the answer is about the user.
fn check_with(device: &Path) -> io::Result<()> {
    match OpenOptions::new().write(true).open(device) {
        Ok(_) => Ok(()),
        Err(e) => Err(io::Error::new(
            e.kind(),
            format!(
                "only whoever is using this computer can connect controllers ({}: {e})",
                device.display()
            ),
        )),
    }
}

#[cfg(test)]
#[path = "../tests/seat.rs"]
mod tests;
