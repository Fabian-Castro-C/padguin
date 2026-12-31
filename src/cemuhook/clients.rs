//! The programs that want to know what players do.

use std::net::SocketAddr;
use std::time::{Duration, Instant};

use super::SLOTS;

/// Programs never say goodbye, but those that are still there keep asking.
const PATIENCE: Duration = Duration::from_secs(5);
/// Dolphin counts as four, one for each slot.
const MOST: usize = 16;

#[derive(Default)]
pub struct Clients(Vec<Client>);

struct Client {
    address: SocketAddr,
    /// Until when it wants to know about each slot.
    until: [Option<Instant>; SLOTS],
    /// How many messages it got.
    count: u32,
}

impl Client {
    fn wants(&self, slot: usize, now: Instant) -> bool {
        self.until[slot].is_some_and(|until| now < until)
    }
}

impl Clients {
    /// Adds some slots to those that a program wants, for a while.
    pub fn subscribe(&mut self, address: SocketAddr, slots: [bool; SLOTS], now: Instant) {
        self.0.retain(|c| (0..SLOTS).any(|slot| c.wants(slot, now)));
        let known = self.0.iter().position(|c| c.address == address);
        let index = known.unwrap_or(self.0.len());
        if index == MOST {
            return;
        }
        if known.is_none() {
            self.0.push(Client {
                address,
                until: [None; SLOTS],
                count: 0,
            });
        }
        let wanted = self.0[index].until.iter_mut().zip(slots);
        for (until, _) in wanted.filter(|(_, is_wanted)| *is_wanted) {
            *until = Some(now + PATIENCE);
        }
    }

    /// Those who want to know about a slot, with the number of their next message.
    pub fn of(&mut self, slot: usize, now: Instant) -> impl Iterator<Item = (SocketAddr, u32)> {
        let clients = self.0.iter_mut().filter(move |c| c.wants(slot, now));
        clients.map(|client| {
            client.count = client.count.wrapping_add(1);
            (client.address, client.count)
        })
    }
}

#[cfg(test)]
#[path = "../../tests/cemuhook/clients.rs"]
mod tests;
