//! Connects to a controller, with help from the privileged helper.
//!
//! See `link-helper/src/main.rs` for why the kernel cannot do it well enough.

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use super::l2cap::{Address, Socket};
use super::scan::Adapter;

/// Where packages put it, and where `scripts/install.sh` does.
const HELPERS: [&str; 2] = [
    "/usr/lib/padguin/padguin-link",
    "/usr/local/libexec/padguin-link",
];
/// Radio links often fail to start, so one failure means little.
const ATTEMPTS: u32 = 4;

pub fn helper_is_installed() -> bool {
    helper().is_some()
}

fn helper() -> Option<&'static str> {
    HELPERS.into_iter().find(|path| Path::new(path).exists())
}

pub fn connect(adapter: Adapter, peer: Address, timeout: Duration) -> io::Result<Socket> {
    let socket = open_socket(adapter, peer, timeout)?;
    // The console does this too. Without it, everything still works, but three
    // controllers that vibrate at once run out of air time.
    let _ = socket.use_2m_phy();
    Ok(socket)
}

fn open_socket(adapter: Adapter, peer: Address, timeout: Duration) -> io::Result<Socket> {
    let Some(helper) = helper() else {
        // The kernel then opens the link itself, on its own terms.
        return Socket::connect(adapter.address, peer, timeout);
    };
    let mut attempt = 1;
    loop {
        open_link(helper, adapter.index, peer)?;
        // This is a race: about 15 ms after the link opens, the kernel offers it
        // to BlueZ, unless a socket like this one has already claimed it.
        match Socket::connect(adapter.address, peer, timeout) {
            Err(e) if never_answered(&e) && attempt < ATTEMPTS => attempt += 1,
            result => return result,
        }
    }
}

/// Whether the link opened but the peer stayed silent (HCI 0x3e). The kernel
/// has no error of its own for that and falls back to `ENOSYS`.
fn never_answered(e: &io::Error) -> bool {
    e.raw_os_error() == Some(libc::ENOSYS)
}

fn open_link(helper: &str, adapter: u16, peer: Address) -> io::Result<()> {
    let output = Command::new(helper)
        .args([&adapter.to_string(), &peer.to_string(), peer.kind()])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| io::Error::other(format!("cannot run {helper}: {e}")))?;
    if output.status.success() {
        return Ok(());
    }
    let message = String::from_utf8_lossy(&output.stderr);
    Err(io::Error::other(message.trim().to_string()))
}
