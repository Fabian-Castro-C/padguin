//! One module per `sw2pad` subcommand.

pub mod grip;
pub mod pair;
pub mod probe;
pub mod run;

use std::error::Error;
use std::time::Duration;

use crate::bluetooth::scan::{self, Found};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const INSTALL_HELPER: &str = "Install it with `sudo scripts/install-helper.sh`.";
const WAIT: Duration = Duration::from_secs(60);

/// Waits up to a minute for a controller that `accept` likes.
fn wait_for(accept: impl Fn(&Found) -> bool) -> Result<Found> {
    let found = scan::find(Some(WAIT), accept)?.ok_or("no controller found")?;
    println!("Found {}. Connecting...", found.advertisement.model.name());
    Ok(found)
}
