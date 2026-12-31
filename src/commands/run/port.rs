//! Keeps the port for emulators as the user wants it.

use std::time::{Duration, Instant};

use crate::cemuhook::{Cemuhook, Settings};
use crate::status::Emulators;

pub const RETRY_EVERY: Duration = Duration::from_secs(5);

pub struct Port {
    cemuhook: Cemuhook,
    settings: Settings,
    /// Why it is not open, and when to try again.
    problem: Option<(String, Instant)>,
}

impl Port {
    pub fn new(cemuhook: Cemuhook) -> Self {
        Self {
            cemuhook,
            settings: Settings::default(),
            problem: None,
        }
    }

    pub fn settings(&self) -> Settings {
        self.settings
    }

    /// Returns what the log should say, if anything. Controllers work without it, so
    /// it is never an error.
    pub fn configure(&mut self, settings: Settings, now: Instant) -> Option<String> {
        let is_same = settings == self.settings;
        let before = self.problem.take().filter(|_| is_same);
        self.settings = settings;
        let port = settings.port.get();
        match self.cemuhook.configure(settings) {
            Ok(()) => before.map(|_| format!("Emulators can read what players do on port {port}.")),
            Err(e) => {
                let problem = format!("Emulators cannot read what players do: port {port}: {e}");
                let is_old = before.is_some_and(|(old, _)| old == problem);
                self.problem = Some((problem.clone(), now + RETRY_EVERY));
                (!is_old).then_some(problem)
            }
        }
    }

    /// Tries again if it is time to. Another program may have let go of the port.
    pub fn retry(&mut self, now: Instant) -> Option<String> {
        let is_due = self.problem.as_ref().is_some_and(|(_, due)| now >= *due);
        is_due.then(|| self.configure(self.settings, now)).flatten()
    }

    pub fn state(&self) -> Emulators {
        let port = self.settings.port.get();
        match self.problem {
            _ if !self.settings.enabled => Emulators::Off,
            Some(_) => Emulators::Blocked(port),
            None => Emulators::Ready(port),
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/commands/run/port.rs"]
mod tests;
