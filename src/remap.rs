//! Makes buttons act like other buttons.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::protocol::buttons::Buttons;

/// What some buttons do instead of their own job. The rest stay as they are.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(transparent)]
pub struct Remap(BTreeMap<Source, Target>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
struct Source(Buttons);

/// Any number of buttons at once, even none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
struct Target(Buttons);

const NOTHING: &str = "none";

impl Remap {
    pub fn apply(&self, held: Buttons) -> Buttons {
        let pressed = || self.0.iter().filter(|(from, _)| held.contains(from.0));
        let untouched = pressed().fold(held, |rest, (from, _)| rest.without(from.0));
        pressed().fold(untouched, |all, (_, to)| all | to.0)
    }

    /// Adds the changes of `other`, which win over these.
    pub fn with(&self, other: &Self) -> Self {
        let both = self.0.iter().chain(&other.0);
        Self(both.map(|(&from, &to)| (from, to)).collect())
    }
}

impl TryFrom<String> for Source {
    type Error = String;

    fn try_from(name: String) -> Result<Self, String> {
        button(&name).map(Self)
    }
}

impl TryFrom<String> for Target {
    type Error = String;

    fn try_from(names: String) -> Result<Self, String> {
        if names.trim().eq_ignore_ascii_case(NOTHING) {
            return Ok(Self(Buttons::default()));
        }
        let buttons = names.split('+').map(button);
        let all = buttons.reduce(|all, next| Ok(all? | next?));
        all.unwrap_or_else(|| button("")).map(Self)
    }
}

fn button(name: &str) -> Result<Buttons, String> {
    Buttons::parse(name.trim()).ok_or_else(|| format!("there is no button called `{name}`"))
}

#[cfg(test)]
#[path = "../tests/remap.rs"]
mod tests;
