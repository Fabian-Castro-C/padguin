//! `sw2pad run`: turn a controller into an Xbox gamepad until interrupted.

use std::convert::Infallible;
use std::io;

use super::{INSTALL_HELPER, Result};
use crate::bluetooth::{link, scan};
use crate::controller::Controller;
use crate::gamepad::xbox::XboxPad;
use crate::pace::Pace;

const MEASURED_REPORTS: usize = 100;
const SLOW_HZ: f64 = 100.0;

pub fn run() -> Result<Infallible> {
    if !link::helper_is_installed() {
        println!("The link helper is missing, so controllers will be slow and may not wake.");
        println!("{INSTALL_HELPER}\n");
    }
    loop {
        println!("Waiting. Press any button on a paired controller, or hold Sync on another.");
        let Some(found) = scan::find(None, |f| f.advertisement.is_pairing() || f.is_calling_us())?
        else {
            continue;
        };
        let name = found.advertisement.model.name();
        let mut controller = match Controller::connect(&found) {
            Ok(controller) => controller,
            Err(e) => {
                println!("Could not connect to {name}: {e}");
                continue;
            }
        };
        let mut pad = XboxPad::new()
            .map_err(|e| format!("cannot create the virtual gamepad in /dev/uinput: {e}"))?;
        println!("{name} is ready as an Xbox 360 gamepad. Press Ctrl+C to quit.");
        let Err(e) = forward(&mut controller, &mut pad);
        println!("{name} disconnected: {e}\n");
    }
}

/// Copies the controller to the gamepad until one of them fails.
fn forward(controller: &mut Controller, pad: &mut XboxPad) -> io::Result<Infallible> {
    let mut last = controller.next_sample()?;
    let mut gaps = Vec::with_capacity(MEASURED_REPORTS);
    loop {
        let sample = controller.next_sample()?;
        pad.update(&sample.state)?;
        if gaps.len() < MEASURED_REPORTS {
            gaps.push(sample.at - last.at);
            if gaps.len() == MEASURED_REPORTS {
                warn_if_slow(&gaps);
            }
        }
        last = sample;
    }
}

fn warn_if_slow(gaps: &[std::time::Duration]) {
    if let Some(pace) = Pace::of(gaps.to_vec())
        && pace.hz < SLOW_HZ
    {
        println!("Slow connection: {:.0} Hz instead of 133.", pace.hz);
    }
}
