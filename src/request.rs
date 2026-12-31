//! What the user can ask of a running Padguin.

use crate::gamepad::Mode;
use crate::named::Named;
use crate::percent::Percent;

/// Player numbers start at 1. Without them, a request applies to everyone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    /// Changes nothing.
    Status,
    Join(Option<(usize, usize)>),
    Split(Option<usize>),
    /// Gives a player the number of another one, while those in between make room.
    Move(usize, usize),
    Mode(Mode, Option<usize>),
    Vibration(Percent),
    /// Whether emulators can read what players do.
    Cemuhook(bool),
    /// Makes controllers call this computer when a button wakes them.
    Pair(Option<usize>),
    /// Makes the controllers of a player vibrate for a moment, this hard.
    Find(usize, Percent),
    Disconnect(usize),
}

impl Request {
    pub fn parse(words: &[&str]) -> Option<Self> {
        let number = |word: &str| word.parse().ok();
        Some(match words {
            ["status"] => Self::Status,
            ["join"] => Self::Join(None),
            ["join", a, b] => Self::Join(Some((number(a)?, number(b)?))),
            ["split"] => Self::Split(None),
            ["split", player] => Self::Split(Some(number(player)?)),
            ["move", player, place] => Self::Move(number(player)?, number(place)?),
            ["mode", mode] => Self::Mode(Mode::parse(mode)?, None),
            ["mode", mode, player] => Self::Mode(Mode::parse(mode)?, Some(number(player)?)),
            ["vibration", level] => Self::Vibration(Percent::parse(level)?),
            ["cemuhook", "on"] => Self::Cemuhook(true),
            ["cemuhook", "off"] => Self::Cemuhook(false),
            ["pair"] => Self::Pair(None),
            ["pair", player] => Self::Pair(Some(number(player)?)),
            ["find", player] => Self::Find(number(player)?, Percent::FULL),
            ["find", player, level] => Self::Find(number(player)?, Percent::parse(level)?),
            ["disconnect", player] => Self::Disconnect(number(player)?),
            _ => return None,
        })
    }

    /// Undoes [`Request::parse`].
    pub fn encode(&self) -> String {
        let with = |words: &str, player: &Option<usize>| match player {
            Some(player) => format!("{words} {player}"),
            None => words.to_string(),
        };
        match self {
            Self::Status => "status".into(),
            Self::Join(None) => "join".into(),
            Self::Join(Some((a, b))) => format!("join {a} {b}"),
            Self::Split(player) => with("split", player),
            Self::Move(player, number) => format!("move {player} {number}"),
            Self::Mode(mode, player) => with(&format!("mode {}", mode.name()), player),
            Self::Vibration(level) => format!("vibration {}", level.get()),
            Self::Cemuhook(true) => "cemuhook on".into(),
            Self::Cemuhook(false) => "cemuhook off".into(),
            Self::Pair(player) => with("pair", player),
            Self::Find(player, level) => format!("find {player} {}", level.get()),
            Self::Disconnect(player) => format!("disconnect {player}"),
        }
    }
}

#[cfg(test)]
#[path = "../tests/request.rs"]
mod tests;
