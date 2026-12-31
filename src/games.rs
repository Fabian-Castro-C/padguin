//! Finds out which programs are running, to know what is being played.

use std::fs;
use std::io;

/// A running program, by every name the user may call it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub label: String,
    /// Certainly a game, because Steam says so.
    pub is_game: bool,
    /// Already simplified.
    names: Vec<String>,
}

impl Program {
    /// Ignores case, spaces and punctuation: "Fall Guys" is also "fallguys".
    pub fn is_called(&self, name: &str) -> bool {
        self.names.contains(&simplify(name))
    }

    /// Understands a command line. `None` if it says nothing useful.
    pub fn from_command(args: &[&str]) -> Option<Self> {
        let name = file_name(args.first()?);
        if name == "reaper" && args.get(1) == Some(&"SteamLaunch") {
            return Self::from_steam(&args[2..]);
        }
        let names = vec![simplify(name)];
        (!names[0].is_empty()).then(|| Self {
            label: name.to_string(),
            is_game: false,
            names,
        })
    }

    /// Steam starts every game through a program that gets the number of the game
    /// and its whole command, which has the game's folder.
    fn from_steam(args: &[&str]) -> Option<Self> {
        let id = args.iter().find_map(|a| a.strip_prefix("AppId="))?;
        let mut folders = args.iter().filter_map(|a| steam_folder(a));
        let folder = folders.rfind(|f| !is_steam_tool(f));
        let names = [Some(id), folder].into_iter().flatten().map(simplify);
        Some(Self {
            label: folder.map_or_else(|| format!("Steam game {id}"), str::to_string),
            is_game: true,
            names: names.collect(),
        })
    }
}

/// Every program that this user can see.
pub fn running() -> io::Result<Vec<Program>> {
    let mut programs = Vec::new();
    for entry in fs::read_dir("/proc")?.flatten() {
        let is_process = |name: &str| name.bytes().all(|b| b.is_ascii_digit());
        if !entry.file_name().to_str().is_some_and(is_process) {
            continue;
        }
        // It may have ended since.
        let Ok(command) = fs::read(entry.path().join("cmdline")) else {
            continue;
        };
        let command = String::from_utf8_lossy(&command);
        let args: Vec<&str> = command.trim_end_matches('\0').split('\0').collect();
        programs.extend(Program::from_command(&args));
    }
    Ok(programs)
}

/// The last part of a Linux or Windows path, without ".exe".
fn file_name(path: &str) -> &str {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let stem = name.len().saturating_sub(4);
    match name.get(stem..) {
        Some(end) if end.eq_ignore_ascii_case(".exe") => &name[..stem],
        _ => name,
    }
}

/// The folder of a game in a Steam library, if the path is inside of one.
fn steam_folder(path: &str) -> Option<&str> {
    let (_, inside) = path.split_once("/steamapps/common/")?;
    inside.split('/').next()
}

fn is_steam_tool(folder: &str) -> bool {
    ["Proton", "SteamLinuxRuntime", "Steamworks"]
        .iter()
        .any(|tool| folder.starts_with(tool))
}

/// What stays of a name without case, spaces and punctuation.
pub fn simplify(name: &str) -> String {
    let letters = name.chars().filter(|c| c.is_alphanumeric());
    letters.flat_map(char::to_lowercase).collect()
}

#[cfg(test)]
#[path = "../tests/games.rs"]
mod tests;
