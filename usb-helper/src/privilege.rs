//! Gives up the privilege of the helper once it is not needed.

use std::io;

use nix::sys::prctl;
use nix::unistd::{getgid, setresgid};

pub fn give_up() -> io::Result<()> {
    let own = getgid();
    setresgid(own, own, own)?;
    // Without this, other programs of the same user could take the socket of the
    // kernel from this one, and with it plug in anything.
    prctl::set_dumpable(false)?;
    Ok(())
}
