//! Takes as long to accept a stream as it lasts, because the host sends more as
//! soon as it can. For sound, this is the clock.

use std::collections::VecDeque;
use std::time::Instant;

use super::wire::Transfer;

#[derive(Default)]
pub struct Pacer {
    /// With the moment when each one ends.
    playing: VecDeque<(Instant, Transfer)>,
}

impl Pacer {
    /// Starts after everything that is already playing.
    pub fn play(&mut self, transfer: Transfer, now: Instant) {
        let start = self.playing.back().map_or(now, |(end, _)| *end);
        self.playing
            .push_back((start + transfer.duration(), transfer));
    }

    /// When the next one ends. `None` if nothing is playing.
    pub fn next(&self) -> Option<Instant> {
        self.playing.front().map(|(end, _)| *end)
    }

    pub fn finished(&mut self, now: Instant) -> Vec<Transfer> {
        let count = self.playing.partition_point(|(end, _)| *end <= now);
        self.playing.drain(..count).map(|(_, t)| t).collect()
    }

    /// Returns whether it was playing.
    pub fn cancel(&mut self, id: u32) -> bool {
        let found = self.playing.iter().position(|(_, t)| t.id == id);
        found.and_then(|i| self.playing.remove(i)).is_some()
    }
}

#[cfg(test)]
#[path = "../../tests/usb/pacer.rs"]
mod tests;
