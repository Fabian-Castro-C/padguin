//! Finds, creates and edits the file, keeping what the user wrote in it.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, value};

use crate::percent::Percent;

const TEMPLATE: &str = include_str!("template.toml");
const VIBRATION: &str = "vibration";

pub fn path() -> io::Result<PathBuf> {
    let folder = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".config")))
        .ok_or_else(|| io::Error::other("$HOME is not set"))?;
    Ok(folder.join("sw2pad/config.toml"))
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
    create(path)?;
    let text = edit(&read(path)?, game, level).map_err(io::Error::other)?;
    replace(path, &text)
}

fn edit(text: &str, game: Option<&str>, level: Percent) -> Result<String, String> {
    let mut document: DocumentMut = text
        .parse()
        .map_err(|_| "config.toml has a mistake. Fix it first")?;
    let own = game.and_then(|key| {
        let games = document.get_mut("games")?.as_table_like_mut()?;
        let rules = games.get_mut(key)?.as_table_like_mut()?;
        rules.get_mut(VIBRATION)
    });
    let level = i64::from(level.get());
    match own {
        Some(item) => put(item, level),
        None => put(&mut document[VIBRATION], level),
    }
    Ok(document.to_string())
}

/// Changes a number but not the comment after it.
fn put(item: &mut Item, number: i64) {
    let decor = item.as_value().map(|old| old.decor().clone());
    *item = value(number);
    if let (Some(new), Some(decor)) = (item.as_value_mut(), decor) {
        *new.decor_mut() = decor;
    }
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
