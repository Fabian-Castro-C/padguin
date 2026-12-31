//! `sw2pad window`: open the window, which is a program of its own.

use std::os::unix::process::CommandExt;
use std::process::Command;

use super::Result;
use crate::service;

pub fn run() -> Result<()> {
    let program = service::sibling("sw2pad-window")?;
    // Returns only if it could not start.
    let error = Command::new(&program).exec();
    Err(format!("cannot open {}: {error}", program.display()).into())
}
