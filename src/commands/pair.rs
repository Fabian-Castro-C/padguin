//! `sw2pad pair`: make a controller call this computer when it wakes up.

use super::{Result, wait_for_sync};
use crate::controller::Controller;

pub fn run() -> Result<()> {
    println!("The controller will stop waking the console it is paired with.");
    println!("To use it there again, pair it again from the console.\n");
    let found = wait_for_sync()?;
    Controller::connect(&found)?.pair_with(found.adapter.bytes)?;
    println!("Paired. Start `sw2pad run` and press any button on the controller.");
    Ok(())
}
