//! `padguin status`, `join`, `split`, `mode` and others: talk to the running Padguin.

use super::Result;
use crate::control;
use crate::request::Request;

pub fn run(request: &Request) -> Result<()> {
    println!("{}", control::send(request)?);
    Ok(())
}
