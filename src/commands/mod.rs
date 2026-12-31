//! One module per `padguin` subcommand.

pub mod ask;
pub mod config;
pub mod pair;
pub mod probe;
pub mod run;
pub mod screen;
pub mod service;
pub mod set;
pub mod show;
pub mod window;

use std::error::Error;
use std::time::Duration;

use crate::bluetooth::scan::{self, Found};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const INSTALL: &str = "Reinstall Padguin, or run `sudo scripts/install.sh` if you compiled it.";
const WAIT: Duration = Duration::from_secs(60);

/// Waits up to a minute for a controller that `accept` likes.
fn wait_for(accept: impl Fn(&Found) -> bool) -> Result<Found> {
    let found = scan::find(Some(WAIT), accept)?.ok_or("no controller found")?;
    println!("Found {}. Connecting...", found.advertisement.model.label());
    Ok(found)
}
