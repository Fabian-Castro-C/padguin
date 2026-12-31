//! Creates a virtual mouse for each player who needs one.

use std::io;
use std::time::{Duration, Instant};

use crate::mouse::Pointer;

pub type Mouse = Box<dyn Pointer>;

const RETRY_AFTER: Duration = Duration::from_secs(5);

pub(super) struct Mice {
    create: Box<dyn FnMut() -> io::Result<Mouse>>,
    /// Why there is no mouse, and when to try again.
    problem: Option<(String, Instant)>,
}

impl Mice {
    pub(super) fn new(create: impl FnMut() -> io::Result<Mouse> + 'static) -> Self {
        Self {
            create: Box::new(create),
            problem: None,
        }
    }

    /// Returns `None` if there cannot be one for now. The gamepad works without it.
    pub(super) fn create(&mut self, now: Instant) -> Option<Mouse> {
        if self.problem.as_ref().is_some_and(|(_, due)| now < *due) {
            return None;
        }
        match (self.create)() {
            Ok(mouse) => {
                self.problem = None;
                Some(mouse)
            }
            Err(e) => {
                self.problem = Some((e.to_string(), now + RETRY_AFTER));
                None
            }
        }
    }

    pub(super) fn problem(&self) -> Option<&str> {
        self.problem.as_ref().map(|(problem, _)| problem.as_str())
    }
}

#[cfg(test)]
#[path = "../../tests/players/mice.rs"]
mod tests;
