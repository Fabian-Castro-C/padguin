//! What does not work right now.

use std::collections::BTreeMap;

/// What can fail while the rest keeps working.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Radio,
    Config,
    Gamepad,
    Mouse,
}

#[derive(Debug, Default)]
pub struct Problems(BTreeMap<Part, String>);

impl Problems {
    /// Takes the state of a part, and `None` if it works. Returns whether that is
    /// news, which is what deserves a line in the log.
    pub fn set(&mut self, part: Part, problem: Option<&str>) -> bool {
        if self.0.get(&part).map(String::as_str) == problem {
            return false;
        }
        match problem {
            Some(problem) => drop(self.0.insert(part, problem.to_string())),
            None => drop(self.0.remove(&part)),
        }
        true
    }

    pub fn list(&self) -> Vec<String> {
        self.0.values().cloned().collect()
    }
}

#[cfg(test)]
#[path = "../../../tests/commands/run/problems.rs"]
mod tests;
