//! `sw2pad start`, `stop` and `autostart`: control the background service.

use std::thread::sleep;
use std::time::{Duration, Instant};

use super::Result;
use crate::{control, service};

const PATIENCE: Duration = Duration::from_secs(5);

pub fn start() -> Result<()> {
    if control::is_running() {
        println!("sw2pad is already running.");
        return Ok(());
    }
    launch()?;
    println!("sw2pad is running in the background.");
    Ok(())
}

/// Starts the service and waits until it takes requests.
pub fn launch() -> Result<()> {
    service::start()?;
    if !settles(true) {
        return Err("it did not start. See `journalctl --user -u sw2pad`".into());
    }
    Ok(())
}

pub fn stop() -> Result<()> {
    if !control::is_running() {
        println!("sw2pad is not running.");
        return Ok(());
    }
    service::stop()?;
    if !settles(false) {
        return Err("it is running in a terminal. Press Ctrl+C there".into());
    }
    println!("sw2pad stopped.");
    Ok(())
}

pub fn autostart(on: bool) -> Result<()> {
    service::set_autostart(on)?;
    println!(
        "sw2pad will {} when you log in.",
        if on { "start" } else { "not start" }
    );
    Ok(())
}

/// Waits until sw2pad runs, or until it no longer does.
fn settles(running: bool) -> bool {
    let deadline = Instant::now() + PATIENCE;
    while control::is_running() != running {
        if Instant::now() >= deadline {
            return false;
        }
        sleep(Duration::from_millis(50));
    }
    true
}
