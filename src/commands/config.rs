//! `padguin config`: open the configuration file.

use std::env;
use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::process::Command;

use super::Result;
use crate::config;

pub fn run() -> Result<()> {
    let path = config::path()?;
    config::create(&path)?;
    println!("{}", path.display());
    if io::stdout().is_terminal() {
        edit()?;
    }
    Ok(())
}

/// Opens the file in this terminal and waits. Returns whether there is an editor.
pub fn edit() -> Result<bool> {
    let path = config::path()?;
    config::create(&path)?;
    let Some(editor) = editor() else {
        return Ok(false);
    };
    // The variable may have arguments too, so let the shell split it.
    Command::new("sh")
        .args(["-c", "$PADGUIN_EDITOR \"$1\"", "sh"])
        .arg(&path)
        .env("PADGUIN_EDITOR", editor)
        .status()?;
    Ok(true)
}

fn editor() -> Option<OsString> {
    let set = ["VISUAL", "EDITOR"].into_iter().filter_map(env::var_os);
    set.into_iter().find(|editor| !editor.is_empty())
}
