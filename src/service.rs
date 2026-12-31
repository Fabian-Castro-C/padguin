//! Keeps Padguin running in the background, as a systemd service of this user.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

const UNIT: &str = "padguin.service";

pub fn start() -> io::Result<()> {
    install()?;
    systemctl(&["start", UNIT])
}

pub fn stop() -> io::Result<()> {
    systemctl(&["stop", UNIT])
}

/// Whether the running Padguin is the service, and not one in a terminal.
pub fn is_active() -> bool {
    systemctl(&["is-active", UNIT]).is_ok()
}

/// Chooses whether it starts with the session.
pub fn set_autostart(on: bool) -> io::Result<()> {
    install()?;
    systemctl(&[if on { "enable" } else { "disable" }, UNIT])
}

pub fn has_autostart() -> bool {
    systemctl(&["is-enabled", UNIT]).is_ok()
}

/// Writes the unit file, unless it is already there and up to date.
fn install() -> io::Result<()> {
    let unit = unit(&sibling("padguin")?)?;
    let path = path()?;
    if fs::read_to_string(&path).is_ok_and(|old| old == unit) {
        return Ok(());
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, unit)?;
    systemctl(&["daemon-reload"])
}

/// A program of Padguin, which lives in the same folder as this one.
pub fn sibling(name: &str) -> io::Result<PathBuf> {
    Ok(env::current_exe()?.with_file_name(name))
}

fn path() -> io::Result<PathBuf> {
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".config")))
        .ok_or_else(|| io::Error::other("$HOME is not set"))?;
    Ok(config.join("systemd/user").join(UNIT))
}

fn unit(program: &Path) -> io::Result<String> {
    let program = program
        .to_str()
        .ok_or_else(|| io::Error::other("the path of Padguin is not valid text"))?
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%")
        .replace('$', "$$");
    Ok(format!(
        "\
# Written by Padguin, which replaces any change.
[Unit]
Description=Nintendo Switch 2 controllers as gamepads

[Service]
# Do not harden this: most options imply NoNewPrivileges, and then the helper that
# opens the Bluetooth links has no effect.
ExecStart=\"{program}\" run
Restart=on-failure
RestartSec=3

[Install]
WantedBy=default.target
"
    ))
}

fn systemctl(args: &[&str]) -> io::Result<()> {
    let output = Command::new("systemctl")
        .arg("--user")
        .args(args)
        .output()
        .map_err(|e| io::Error::other(format!("cannot run systemctl: {e}")))?;
    if output.status.success() {
        return Ok(());
    }
    let message = String::from_utf8_lossy(&output.stderr);
    Err(io::Error::other(message.trim().to_string()))
}

#[cfg(test)]
#[path = "../tests/service.rs"]
mod tests;
