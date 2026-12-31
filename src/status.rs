//! Who is playing and with what, as sw2pad tells other processes.

use std::fmt;

use crate::gamepad::Mode;
use crate::named::Named;
use crate::protocol::advertisement::Model;
use crate::protocol::power::Power;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Status {
    pub players: Vec<Player>,
    /// Why no controller can connect right now, if so.
    pub problem: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    pub number: usize,
    pub mode: Mode,
    /// Uses two Joy-Con as one, even if one of them is away.
    pub joined: bool,
    pub controllers: Vec<Controller>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Controller {
    pub model: Model,
    /// Whether any button connects it to this computer.
    pub paired: bool,
    pub power: Option<Power>,
}

impl Status {
    pub fn controllers(&self) -> impl Iterator<Item = &Controller> {
        self.players.iter().flat_map(|p| &p.controllers)
    }

    /// One line per item. The controllers follow their player.
    pub fn encode(&self) -> String {
        let mut lines = Vec::new();
        if let Some(problem) = &self.problem {
            lines.push(format!("problem {}", problem.replace('\n', " ")));
        }
        for player in &self.players {
            let joined = if player.joined { "joined" } else { "single" };
            let (number, mode) = (player.number, player.mode.name());
            lines.push(format!("player {number} {mode} {joined}"));
            for c in &player.controllers {
                let paired = if c.paired { "paired" } else { "guest" };
                let power = c.power.map_or("unknown".into(), Power::encode);
                lines.push(format!("controller {} {paired} {power}", c.model.name()));
            }
        }
        lines.join("\n")
    }

    /// Undoes [`Status::encode`].
    pub fn parse(text: &str) -> Option<Self> {
        let mut status = Self::default();
        for line in text.lines() {
            let (kind, rest) = line.split_once(' ')?;
            let words: Vec<&str> = rest.split(' ').collect();
            match (kind, &words[..]) {
                ("problem", _) => status.problem = Some(rest.to_string()),
                ("player", [number, mode, joined]) => status.players.push(Player {
                    number: number.parse().ok()?,
                    mode: Mode::parse(mode)?,
                    joined: *joined == "joined",
                    controllers: Vec::new(),
                }),
                ("controller", [model, paired, power]) => {
                    status.players.last_mut()?.controllers.push(Controller {
                        model: Model::parse(model)?,
                        paired: *paired == "paired",
                        power: Power::decode(power),
                    });
                }
                _ => return None,
            }
        }
        Some(status)
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let problem = self.problem.iter().map(|p| format!("  Problem: {p}"));
        let mut lines: Vec<String> = problem.collect();
        for player in &self.players {
            let controllers: Vec<_> = player.controllers.iter().map(|c| c.to_string()).collect();
            let (number, mode) = (player.number, player.mode.label());
            lines.push(format!(
                "  Player {number} ({mode}): {}",
                controllers.join(" + ")
            ));
        }
        if self.players.is_empty() {
            lines.push("  No controllers connected".into());
        }
        write!(f, "{}", lines.join("\n"))
    }
}

impl fmt::Display for Controller {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.model.label())?;
        match self.power {
            Some(power) => write!(f, " {power}"),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "../tests/status.rs"]
mod tests;
