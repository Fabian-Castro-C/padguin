//! Makes buttons act like other buttons, also like those of a mouse.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

use crate::mouse::Clicks;
use crate::protocol::buttons::Buttons;

/// What some buttons do instead of their own job. The rest stay as they are.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(transparent)]
pub struct Remap(BTreeMap<Source, Target>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
struct Source(Buttons);

/// Any number of buttons at once, even none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(try_from = "String")]
struct Target {
    buttons: Buttons,
    clicks: Clicks,
}

pub const NOTHING: &str = "none";

impl Remap {
    /// The buttons of the controller that count as held.
    pub fn apply(&self, held: Buttons) -> Buttons {
        let used = self.used(held);
        let untouched = used.fold(held, |rest, (from, _)| rest.without(from.0));
        self.used(held)
            .fold(untouched, |all, (_, to)| all | to.buttons)
    }

    /// The buttons of the mouse that count as held.
    pub fn clicks(&self, held: Buttons) -> Clicks {
        let used = self.used(held);
        used.fold(Clicks::default(), |all, (_, to)| all | to.clicks)
    }

    /// Every button that does something else, and what, by name.
    pub fn entries(&self) -> Vec<(Buttons, String)> {
        let entries = self.0.iter();
        entries.map(|(from, to)| (from.0, to.to_string())).collect()
    }

    /// Whether any button can click.
    pub fn has_clicks(&self) -> bool {
        self.0.values().any(|to| !to.clicks.is_empty())
    }

    fn used(&self, held: Buttons) -> impl Iterator<Item = (&Source, &Target)> {
        self.0.iter().filter(move |(from, _)| held.contains(from.0))
    }

    /// Adds the changes of `other`, which win over these.
    pub fn with(&self, other: &Self) -> Self {
        let both = self.0.iter().chain(&other.0);
        Self(both.map(|(&from, &to)| (from, to)).collect())
    }
}

impl FromIterator<(Buttons, Clicks)> for Remap {
    fn from_iter<I: IntoIterator<Item = (Buttons, Clicks)>>(clicks: I) -> Self {
        let entry = |(from, clicks)| {
            let to = Target {
                clicks,
                ..Target::default()
            };
            (Source(from), to)
        };
        Self(clicks.into_iter().map(entry).collect())
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = self.buttons.names().into_iter().chain(self.clicks.names());
        let names: Vec<_> = names.collect();
        match names.is_empty() {
            true => f.write_str(NOTHING),
            false => f.write_str(&names.join("+")),
        }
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
            return Ok(Self::default());
        }
        names.split('+').try_fold(Self::default(), |mut all, name| {
            match Clicks::parse(name.trim()) {
                Some(click) => all.clicks = all.clicks | click,
                None => all.buttons = all.buttons | button(name)?,
            }
            Ok(all)
        })
    }
}

/// Says what a button should do the way this program does, if it is possible.
pub fn target(names: &str) -> Result<String, String> {
    Target::try_from(names.to_string()).map(|to| to.to_string())
}

pub fn button(name: &str) -> Result<Buttons, String> {
    Buttons::parse(name.trim()).ok_or_else(|| format!("there is no button called `{name}`"))
}

#[cfg(test)]
#[path = "../tests/remap.rs"]
mod tests;
