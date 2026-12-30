//! `sw2pad pair`: make a controller call this computer when it wakes up.

use super::{INSTALL_HELPER, Result, wait_for};
use crate::bluetooth::link;
use crate::controller::Controller;

pub fn run() -> Result<()> {
    // Checked first: without it, a paired controller may ignore this computer
    // and would no longer wake its console either.
    if !link::helper_is_installed() {
        return Err(format!("pairing needs the link helper. {INSTALL_HELPER}").into());
    }
    println!("The controller will stop waking the console it is paired with.");
    println!("To use it there again, pair it again from the console.\n");
    println!("Hold Sync on the controller until its lights sweep...");
    let found = wait_for(|f| f.advertisement.is_pairing())?;
    Controller::connect(&found)?.pair_with(found.adapter.address.bytes)?;
    println!("Paired. Start `sw2pad run` and press any button on the controller.");
    Ok(())
}
