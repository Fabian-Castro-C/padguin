//! Knows who is playing and who wants to know, and writes the messages.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::net::SocketAddr;
use std::time::Instant;

use super::answer::{self, Moment};
use super::clients::Clients;
use super::request::{self, Request};
use super::{Letter, SLOTS, packet};
use crate::controller::State;
use crate::event::PadId;
use crate::stopwatch::Stopwatch;

pub struct Desk {
    /// Different in each run.
    id: u32,
    slots: [Slot; SLOTS],
    clients: Clients,
}

#[derive(Default)]
struct Slot {
    pad: Option<PadId>,
    stopwatch: Stopwatch,
    /// Never goes back, not even for another controller: programs would ignore what
    /// seems to come from the past.
    micros: u64,
}

impl Default for Desk {
    fn default() -> Self {
        Self {
            // Its keys are random.
            id: RandomState::new().build_hasher().finish() as u32,
            slots: Default::default(),
            clients: Clients::default(),
        }
    }
}

impl Desk {
    /// Replaces the gamepad that the player had, if any. There is no room for more
    /// than four.
    pub fn arrive(&mut self, player: usize, pad: PadId) {
        let index = player.checked_sub(1);
        if let Some(slot) = index.and_then(|i| self.slots.get_mut(i)) {
            slot.pad = Some(pad);
        }
    }

    /// Lets go of every button, unless the player already has another gamepad.
    pub fn leave(&mut self, pad: PadId, now: Instant) -> Vec<Letter> {
        let Some(index) = self.slot_of(pad) else {
            return Vec::new();
        };
        self.slots[index].pad = None;
        self.tell(index, None, now)
    }

    pub fn moved(&mut self, pad: PadId, state: &State, now: Instant) -> Vec<Letter> {
        let Some(index) = self.slot_of(pad) else {
            return Vec::new();
        };
        let slot = &mut self.slots[index];
        let seconds = slot.stopwatch.lap(state.motion.clock);
        slot.micros += (seconds * 1e6).round() as u64;
        self.tell(index, Some(state), now)
    }

    /// Handles whatever arrives, and returns the messages to reply with.
    pub fn answer(&mut self, message: &[u8], from: SocketAddr, now: Instant) -> Vec<Vec<u8>> {
        match Request::parse(message) {
            Some(Request::Version) => {
                vec![packet::seal(self.id, request::VERSION, &answer::version())]
            }
            Some(Request::Slots(slots)) => {
                let answer = |i: usize| answer::slot(i, self.slots[i].pad.is_some());
                let seal = |i| packet::seal(self.id, request::SLOT, &answer(i));
                slots.into_iter().map(seal).collect()
            }
            Some(Request::Data(slots)) => {
                self.clients.subscribe(from, slots, now);
                // The next movement is the answer. Cemu asks again after each message, so
                // an immediate one would never end.
                Vec::new()
            }
            None => Vec::new(),
        }
    }

    pub fn forget_clients(&mut self) {
        self.clients = Clients::default();
    }

    fn slot_of(&self, pad: PadId) -> Option<usize> {
        self.slots.iter().position(|slot| slot.pad == Some(pad))
    }

    fn tell(&mut self, index: usize, state: Option<&State>, now: Instant) -> Vec<Letter> {
        let micros = self.slots[index].micros;
        let write = |(address, number)| {
            let contents = answer::data(index, number, &Moment { state, micros });
            (address, packet::seal(self.id, request::DATA, &contents))
        };
        self.clients.of(index, now).map(write).collect()
    }
}

#[cfg(test)]
#[path = "../../tests/cemuhook/desk.rs"]
mod tests;
