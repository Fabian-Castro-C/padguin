//! `padguin`: open the screen, with the service running behind it.

use super::{Result, service};
use crate::{control, screen};

pub fn run() -> Result<()> {
    if !control::is_running() {
        println!("Starting Padguin...");
        service::launch()?;
    }
    screen::run()?;
    Ok(())
}
