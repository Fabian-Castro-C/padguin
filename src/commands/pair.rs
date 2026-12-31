//! `padguin pair`: make a controller call this computer when it wakes up.

use std::thread::sleep;
use std::time::{Duration, Instant};

use super::{INSTALL, Result, WAIT, wait_for};
use crate::bluetooth::link;
use crate::control;
use crate::controller::Controller;
use crate::request::Request;
use crate::status::Status;

const PAIRING_TIMEOUT: Duration = Duration::from_secs(10);

pub fn run() -> Result<()> {
    // Checked first: without it, a paired controller may ignore this computer
    // and would no longer wake its console either.
    if !link::helper_is_installed() {
        return Err(format!("pairing needs the link helper. {INSTALL}").into());
    }
    println!("The controller will stop waking the console it is paired with.");
    println!("To use it there again, pair it again from the console.\n");
    println!("Hold Sync on the controller until its lights sweep...");
    if control::is_running() {
        ask_the_service()?;
    } else {
        let found = wait_for(|f| f.advertisement.is_pairing())?;
        Controller::connect(&found)?.pair()?;
    }
    println!("Paired. From now on, any button connects it.");
    Ok(())
}

/// The running Padguin connects any controller in Sync mode before we can.
fn ask_the_service() -> Result<()> {
    let has_guests = |s: &Status| s.controllers().any(|c| !c.paired);
    if !wait_until(WAIT, has_guests)? {
        return Err("no controller found".into());
    }
    control::send(&Request::Pair(None))?;
    if !wait_until(PAIRING_TIMEOUT, |s| !has_guests(s))? {
        return Err("the controller did not answer. Try again".into());
    }
    Ok(())
}

fn wait_until(timeout: Duration, condition: impl Fn(&Status) -> bool) -> Result<bool> {
    let deadline = Instant::now() + timeout;
    loop {
        if condition(&control::send(&Request::Status)?) {
            return Ok(true);
        }
        if Instant::now() >= deadline {
            return Ok(false);
        }
        sleep(Duration::from_millis(200));
    }
}
