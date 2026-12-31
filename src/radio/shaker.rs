//! Shakes a controller for a moment, on top of what the game wants.

use std::time::{Duration, Instant};

use crate::protocol::vibration::Vibration;

/// Two pulses feel like a call. One could be from the game.
const PULSE: Duration = Duration::from_millis(180);
const PAUSE: Duration = Duration::from_millis(110);

#[derive(Default)]
pub struct Shaker {
    /// What the game wants.
    pub wanted: Vibration,
    shake: Option<(Vibration, Instant)>,
}

impl Shaker {
    pub fn shake(&mut self, vibration: Vibration, now: Instant) {
        self.shake = Some((vibration, now));
    }

    /// How the controller should vibrate at this moment.
    pub fn now(&mut self, now: Instant) -> Vibration {
        let Some((vibration, start)) = self.shake else {
            return self.wanted;
        };
        let elapsed = now.saturating_duration_since(start);
        if elapsed < PULSE {
            vibration
        } else if elapsed < PULSE + PAUSE {
            Vibration::default()
        } else if elapsed < 2 * PULSE + PAUSE {
            vibration
        } else {
            self.shake = None;
            self.wanted
        }
    }
}

#[cfg(test)]
#[path = "../../tests/radio/shaker.rs"]
mod tests;
