//! Who is playing and with what, as Padguin tells other processes.

use std::fmt;

use crate::gamepad::Mode;
use crate::grip::Grip;
use crate::named::Named;
use crate::percent::Percent;
use crate::profile::Game;
use crate::protocol::advertisement::Model;
use crate::protocol::buttons::Buttons;
use crate::protocol::calibration::Stick;
use crate::protocol::power::Power;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Status {
    pub players: Vec<Player>,
    /// What does not work right now.
    pub problems: Vec<String>,
    pub game: Option<Game>,
    /// What games see from players who come later.
    pub mode: Mode,
    /// What Joy-Con do when they come.
    pub grip: Grip,
    pub vibration: Percent,
    pub emulators: Emulators,
}

/// Whether emulators can read what players do, and at which port of this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Emulators {
    #[default]
    Off,
    Ready(u16),
    /// Something else is using the port.
    Blocked(u16),
}

impl Emulators {
    fn encode(self) -> String {
        match self {
            Self::Off => "off".into(),
            Self::Ready(port) => format!("ready {port}"),
            Self::Blocked(port) => format!("blocked {port}"),
        }
    }

    fn parse(words: &[&str]) -> Option<Self> {
        Some(match words {
            ["off"] => Self::Off,
            ["ready", port] => Self::Ready(port.parse().ok()?),
            ["blocked", port] => Self::Blocked(port.parse().ok()?),
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    pub number: usize,
    pub mode: Mode,
    /// Uses two Joy-Con as one, even if one of them is away.
    pub joined: bool,
    pub controllers: Vec<Controller>,
    pub input: Input,
    /// What games see of that. Each button is the one that a controller has in its place.
    pub output: Input,
}

/// What a player holds, by the names on the controllers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Input {
    pub buttons: Buttons,
    pub left: Lean,
    pub right: Lean,
}

impl Input {
    fn encode(self) -> String {
        let Self {
            buttons,
            left,
            right,
        } = self;
        format!(
            "{} {} {} {} {}",
            buttons.0, left.x, left.y, right.x, right.y
        )
    }

    fn parse(words: &[&str]) -> Option<Self> {
        let [buttons, sticks @ ..] = words else {
            return None;
        };
        let sticks: Vec<i8> = sticks.iter().flat_map(|s| s.parse()).collect();
        let [x, y, right_x, right_y] = sticks[..] else {
            return None;
        };
        Some(Self {
            buttons: Buttons(buttons.parse().ok()?),
            left: Lean { x, y },
            right: Lean {
                x: right_x,
                y: right_y,
            },
        })
    }
}

/// How far a stick is to the right and up, from -100 to 100.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Lean {
    pub x: i8,
    pub y: i8,
}

impl From<Stick> for Lean {
    fn from(stick: Stick) -> Self {
        let percent = |v: f32| (v * 100.0).round() as i8;
        Self {
            x: percent(stick.x),
            y: percent(stick.y),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Controller {
    pub model: Model,
    /// Whether any button connects it to this computer.
    pub paired: bool,
    pub power: Option<Power>,
    /// Readings per second, once there were enough to tell.
    pub hz: Option<u16>,
}

impl Status {
    pub fn controllers(&self) -> impl Iterator<Item = &Controller> {
        self.players.iter().flat_map(|p| &p.controllers)
    }

    /// One line per item. The controllers follow their player.
    pub fn encode(&self) -> String {
        let one_line = |text: &str| text.replace('\n', " ");
        let mut lines = vec![
            format!("vibration {}", self.vibration.get()),
            format!("emulators {}", self.emulators.encode()),
            format!("mode {}", self.mode.name()),
            format!("grip {}", self.grip.name()),
        ];
        let problems = self.problems.iter().map(|p| one_line(p));
        lines.extend(problems.map(|p| format!("problem {p}")));
        if let Some(Game { label, key }) = &self.game {
            lines.push(format!("game {}", one_line(label)));
            lines.extend(key.iter().map(|k| format!("rules {}", one_line(k))));
        }
        for player in &self.players {
            let joined = if player.joined { "joined" } else { "single" };
            let (number, mode) = (player.number, player.mode.name());
            lines.push(format!("player {number} {mode} {joined}"));
            for c in &player.controllers {
                let paired = if c.paired { "paired" } else { "guest" };
                let power = c.power.map_or("unknown".into(), Power::encode);
                lines.push(format!("controller {} {paired} {power}", c.model.name()));
                lines.extend(c.hz.map(|hz| format!("pace {hz}")));
            }
            lines.push(format!("input {}", player.input.encode()));
            lines.push(format!("output {}", player.output.encode()));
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
                ("vibration", [level]) => status.vibration = Percent::parse(level)?,
                ("mode", [mode]) => status.mode = Mode::parse(mode)?,
                ("grip", [grip]) => status.grip = Grip::parse(grip)?,
                ("emulators", words) => status.emulators = Emulators::parse(words)?,
                ("problem", _) => status.problems.push(rest.to_string()),
                ("game", _) => {
                    status.game = Some(Game {
                        label: rest.to_string(),
                        key: None,
                    });
                }
                ("rules", _) => status.game.as_mut()?.key = Some(rest.to_string()),
                ("player", [number, mode, joined]) => status.players.push(Player {
                    number: number.parse().ok()?,
                    mode: Mode::parse(mode)?,
                    joined: *joined == "joined",
                    controllers: Vec::new(),
                    input: Input::default(),
                    output: Input::default(),
                }),
                ("input", words) => status.players.last_mut()?.input = Input::parse(words)?,
                ("output", words) => status.players.last_mut()?.output = Input::parse(words)?,
                ("controller", [model, paired, power]) => {
                    status.players.last_mut()?.controllers.push(Controller {
                        model: Model::parse(model)?,
                        paired: *paired == "paired",
                        power: Power::decode(power),
                        hz: None,
                    });
                }
                ("pace", [hz]) => {
                    let controller = status.players.last_mut()?.controllers.last_mut()?;
                    controller.hz = Some(hz.parse().ok()?);
                }
                ("player" | "controller" | "vibration" | "mode" | "grip", _) => {
                    return None;
                }
                // Something that a later version tells.
                _ => {}
            }
        }
        Some(status)
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let problems = self.problems.iter().map(|p| format!("  Problem: {p}"));
        let mut lines: Vec<String> = problems.collect();
        lines.extend(self.game.iter().map(|g| format!("  Playing {g}")));
        if self.vibration != Percent::FULL {
            lines.push(format!("  Vibration at {}", self.vibration));
        }
        if self.grip == Grip::Separate {
            lines.push("  Joy-Con stay separate".into());
        }
        match self.emulators {
            Emulators::Ready(_) => {}
            Emulators::Off => lines.push("  Emulators cannot read motion".into()),
            Emulators::Blocked(port) => lines.push(format!(
                "  Emulators cannot read motion: something else is using port {port}"
            )),
        }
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

impl fmt::Display for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let note = if self.key.is_some() {
            " with its own settings"
        } else {
            ""
        };
        write!(f, "{}{note}", self.label)
    }
}

impl fmt::Display for Controller {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.model.label())?;
        if let Some(power) = self.power {
            write!(f, " {power}")?;
        }
        match self.hz {
            Some(hz) => write!(f, ", {hz} Hz"),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "../tests/status.rs"]
mod tests;
