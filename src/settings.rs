//! What sw2pad remembers between runs.

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;

use crate::players::Grip;

/// Falls back to the default if there is nothing usable saved.
pub fn load_grip() -> Grip {
    path()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|text| parse(&text))
        .unwrap_or_default()
}

pub fn save_grip(grip: Grip) -> io::Result<()> {
    let path = path().ok_or_else(|| io::Error::other("$HOME is not set"))?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, format!("{}\n", name(grip)))
}

fn path() -> Option<PathBuf> {
    let state = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".local/state")))?;
    Some(state.join("sw2pad/grip"))
}

fn name(grip: Grip) -> &'static str {
    match grip {
        Grip::Joined => "joined",
        Grip::Separate => "separate",
    }
}

fn parse(text: &str) -> Option<Grip> {
    [Grip::Joined, Grip::Separate]
        .into_iter()
        .find(|&grip| name(grip) == text.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_what_it_writes() {
        for grip in [Grip::Joined, Grip::Separate] {
            assert_eq!(parse(&format!("{}\n", name(grip))), Some(grip));
        }
        assert_eq!(parse("sideways"), None);
    }
}
