//! `sw2pad join` and `sw2pad split`: change how Joy-Con are used.

use super::Result;
use crate::control::{self, Request};

pub fn run(request: &Request) -> Result<()> {
    println!("{}", control::send(request)?);
    Ok(())
}
