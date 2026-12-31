//! `sw2pad status`, `join`, `split`, `mode` and `vibration`: talk to the running sw2pad.

use super::Result;
use crate::control;
use crate::request::Request;

pub fn run(request: &Request) -> Result<()> {
    println!("{}", control::send(request)?);
    Ok(())
}
