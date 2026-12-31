//! Finds, creates and edits the file, keeping what the user wrote in it.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use toml_edit::DocumentMut;

use super::Change;
use crate::percent::Percent;

const TEMPLATE: &str = include_str!("template.toml");

pub fn path() -> io::Result<PathBuf> {
    let folder = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".config")))
        .ok_or_else(|| io::Error::other("$HOME is not set"))?;
    Ok(folder.join("padguin/config.toml"))
}

/// Where the file is, the way people write it.
pub fn shown_path() -> String {
    let home = env::var_os("HOME").unwrap_or_default();
    let path = path().unwrap_or_default();
    match path.strip_prefix(home) {
        Ok(rest) => Path::new("~").join(rest).display().to_string(),
        Err(_) => path.display().to_string(),
    }
}

/// An absent file is like an empty one.
pub(super) fn read(path: &Path) -> io::Result<String> {
    match fs::read_to_string(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        result => result,
    }
}

/// Writes a file with examples, unless there is one already.
pub fn create(path: &Path) -> io::Result<()> {
    if path.exists() {
        return Ok(());
    }
    replace(path, TEMPLATE)
}

/// Saves how strong vibration is: for the game with this key if it has a strength
/// of its own, or else for everything.
pub fn set_vibration(path: &Path, game: Option<&str>, level: Percent) -> io::Result<()> {
    let has_own = |game: &&str| {
        let document = read(path).ok()?.parse::<DocumentMut>().ok()?;
        let rules = document.get("games")?.get(*game)?;
        rules.get("vibration").map(|_| ())
    };
    let game = game.filter(|game| has_own(game).is_some());
    change(path, game, &Change::Vibration(level))
}

/// Saves a change for every game, or for one.
pub fn change(path: &Path, game: Option<&str>, change: &Change) -> io::Result<()> {
    create(path)?;
    let text = change.apply(&read(path)?, game).map_err(io::Error::other)?;
    replace(path, &text)
}

/// Writes the whole file at once, so that nobody reads half of it. Follows links,
/// because many people keep their configuration elsewhere.
fn replace(path: &Path, text: &str) -> io::Result<()> {
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let draft = path.with_extension("toml.new");
    fs::write(&draft, text)?;
    fs::rename(&draft, &path)
}

#[cfg(test)]
#[path = "../../tests/config/file.rs"]
mod tests;
