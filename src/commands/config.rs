//! `sw2pad config`: open the configuration file.

use std::env;
use std::io::{self, IsTerminal};
use std::process::Command;

use super::Result;
use crate::config;

pub fn run() -> Result<()> {
    let path = config::path()?;
    config::create(&path)?;
    println!("{}", path.display());
    let editor = ["VISUAL", "EDITOR"].into_iter().find_map(env::var_os);
    if let Some(editor) = editor.filter(|e| !e.is_empty() && io::stdout().is_terminal()) {
        // The variable may have arguments too, so let the shell split it.
        Command::new("sh")
            .args(["-c", "$SW2PAD_EDITOR \"$1\"", "sh"])
            .arg(&path)
            .env("SW2PAD_EDITOR", editor)
            .status()?;
    }
    Ok(())
}
