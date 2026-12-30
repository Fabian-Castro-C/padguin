//! One module per `sw2pad` subcommand.

pub mod pair;
pub mod probe;
pub mod run;

use std::error::Error;
use std::time::Duration;

use crate::bluetooth::scan::{self, Found};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const INSTALL_HELPER: &str = "Install it with `sudo scripts/install-helper.sh`.";
const SYNC_TIMEOUT: Duration = Duration::from_secs(60);

fn wait_for_sync() -> Result<Found> {
    println!("Hold Sync on the controller until its lights sweep...");
    let found = scan::find(Some(SYNC_TIMEOUT), |f| f.advertisement.is_pairing())?
        .ok_or("no controller in pairing mode found")?;
    println!("Found {}. Connecting...", found.advertisement.model.name());
    Ok(found)
}
