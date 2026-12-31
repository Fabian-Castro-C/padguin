//! The ports where virtual USB devices get plugged in, which belong to the
//! kernel's `vhci-hcd` module.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;

const STATUS: &str = "/sys/devices/platform/vhci_hcd.0/status";
const ATTACH: &str = "/sys/devices/platform/vhci_hcd.0/attach";

const HIGH_SPEED: u32 = 3;
const FREE: &str = "004";

/// Opens the way to plug in devices.
pub fn open() -> io::Result<File> {
    let file = OpenOptions::new().write(true).open(ATTACH);
    file.map_err(|e| {
        io::Error::new(
            e.kind(),
            format!("cannot use virtual USB ports: {}", reason(&e)),
        )
    })
}

/// The group `padguin` owns that file, and packages lend it to this program.
fn reason(e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::PermissionDenied => "padguin-usb lost its permission".into(),
        io::ErrorKind::NotFound => "the kernel module vhci-hcd is missing".into(),
        _ => e.to_string(),
    }
}

/// Plugs in the device at the other end of the socket. Closing that end unplugs it.
pub fn attach(kernels: &UnixStream) -> io::Result<()> {
    let mut file = open()?;
    for port in free_ports(&fs::read_to_string(STATUS)?) {
        // The number of the device means nothing here, but must not be zero.
        let request = format!("{port} {} {} {HIGH_SPEED}", kernels.as_raw_fd(), port + 1);
        match file.write_all(request.as_bytes()) {
            // Someone else was faster.
            Err(e) if e.kind() == io::ErrorKind::ResourceBusy => {}
            result => return result,
        }
    }
    Err(io::Error::other("every virtual USB port is in use"))
}

/// Each line has the kind of port, its number and its state.
fn free_ports(status: &str) -> Vec<u32> {
    let port = |line: &str| {
        let mut words = line.split_whitespace();
        let is_free = words.next()? == "hs";
        let number = words.next()?.parse().ok()?;
        (is_free && words.next()? == FREE).then_some(number)
    };
    status.lines().filter_map(port).collect()
}

#[cfg(test)]
#[path = "../tests/port.rs"]
mod tests;
