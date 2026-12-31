//! The way to create virtual input devices.

use std::io;

use evdev::uinput::{VirtualDevice, VirtualDeviceBuilder};

const PATH: &str = "/dev/uinput";

/// Fails if this user may not create them.
pub fn builder() -> io::Result<VirtualDeviceBuilder<'static>> {
    VirtualDevice::builder()
        .map_err(|e| io::Error::new(e.kind(), format!("cannot use {PATH}: {e}")))
}
