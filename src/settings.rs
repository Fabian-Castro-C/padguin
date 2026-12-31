//! What sw2pad remembers between runs: one small file per setting.

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;

/// A choice between a few named values.
pub trait Setting: Copy + Default + PartialEq + 'static {
    const KEY: &str;
    const VALUES: &[(Self, &str)];

    fn name(self) -> &'static str {
        let named = Self::VALUES.iter().find(|(value, _)| *value == self);
        named.map_or("", |(_, name)| name)
    }

    fn parse(text: &str) -> Option<Self> {
        let named = Self::VALUES.iter().find(|(_, name)| *name == text.trim());
        named.map(|(value, _)| *value)
    }
}

/// Falls back to the default if there is nothing usable saved.
pub fn load<S: Setting>() -> S {
    path::<S>()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|text| S::parse(&text))
        .unwrap_or_default()
}

pub fn save<S: Setting>(setting: S) -> io::Result<()> {
    let path = path::<S>().ok_or_else(|| io::Error::other("$HOME is not set"))?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, format!("{}\n", setting.name()))
}

fn path<S: Setting>() -> Option<PathBuf> {
    let state = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".local/state")))?;
    Some(state.join("sw2pad").join(S::KEY))
}

#[cfg(test)]
#[path = "../tests/settings.rs"]
mod tests;
