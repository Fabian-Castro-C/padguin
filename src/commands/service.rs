//! `padguin start`, `stop` and `autostart`: control the background service.

use std::thread::sleep;
use std::time::{Duration, Instant};

use super::Result;
use crate::{control, service};

const PATIENCE: Duration = Duration::from_secs(5);

pub fn start() -> Result<()> {
    if control::is_running() {
        println!("Padguin is already running.");
        return Ok(());
    }
    launch()?;
    println!("Padguin is running in the background.");
    Ok(())
}

/// Starts the service and waits until it takes requests.
pub fn launch() -> Result<()> {
    service::start()?;
    if !settles(true) {
        return Err("it did not start. See `journalctl --user -u padguin`".into());
    }
    Ok(())
}

pub fn stop() -> Result<()> {
    if !control::is_running() {
        println!("Padguin is not running.");
        return Ok(());
    }
    halt()?;
    println!("Padguin stopped.");
    Ok(())
}

/// Stops the service and waits until it ends. Fails if it is not what is running.
pub fn halt() -> Result<()> {
    let is_service = service::is_active();
    service::stop()?;
    if !is_service && control::is_running() {
        return Err("Padguin is running in a terminal. Press Ctrl+C there".into());
    }
    if !settles(false) {
        return Err("it did not stop. See `journalctl --user -u padguin`".into());
    }
    Ok(())
}

pub fn autostart(on: bool) -> Result<()> {
    service::set_autostart(on)?;
    println!(
        "Padguin will {} when you log in.",
        if on { "start" } else { "not start" }
    );
    Ok(())
}

/// Waits until Padguin runs, or until it no longer does.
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
