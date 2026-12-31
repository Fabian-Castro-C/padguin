//! `sw2pad join`, `split` and `mode`: ask the running sw2pad for a change.

use super::Result;
use crate::control::{self, Request};

pub fn run(request: &Request) -> Result<()> {
    println!("{}", control::send(request)?);
    Ok(())
}
