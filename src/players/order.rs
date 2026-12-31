//! Changes which player is which.
//!
//! Games number players by when each gamepad appeared. So the gamepads stay where
//! they are, and the controllers behind them change places.

use std::io;
use std::mem::swap;

use super::seat::Seat;
use super::{Players, nobody};
use crate::gamepad::{Gamepad, Mode};

impl<G: Gamepad> Players<G> {
    /// Gives a player the number of another one. Those in between make room.
    pub fn renumber(&mut self, player: usize, number: usize) -> io::Result<()> {
        let taken: Vec<usize> = (0..self.seats.len())
            .filter(|&i| self.seats[i].is_some())
            .collect();
        let place = |n: usize| taken.iter().position(|&i| i + 1 == n).ok_or_else(nobody);
        let (from, to) = (place(player)?, place(number)?);
        // Everyone keeps the kind of gamepad that they chose.
        let mut modes: Vec<Mode> = self.seats.iter().flatten().map(|s| s.mode).collect();
        let mut trade = |i: usize| {
            modes.swap(i, i + 1);
            let (before, after) = self.seats.split_at_mut(taken[i + 1]);
            if let (Some(a), Some(b)) = (&mut before[taken[i]], &mut after[0]) {
                a.trade(b);
            }
        };
        if from < to {
            (from..to).for_each(&mut trade);
        } else {
            (to..from).rev().for_each(&mut trade);
        }
        for (i, mode) in taken.into_iter().zip(modes) {
            self.give(i + 1, mode)?;
        }
        self.refresh()
    }
}

impl<G> Seat<G> {
    /// Trades everything but the gamepad and what the game does with it.
    fn trade(&mut self, other: &mut Self) {
        swap(&mut self.devices, &mut other.devices);
        swap(&mut self.joined, &mut other.joined);
        swap(&mut self.usual_mode, &mut other.usual_mode);
        swap(&mut self.aim, &mut other.aim);
        swap(&mut self.mouse, &mut other.mouse);
    }
}

#[cfg(test)]
#[path = "../../tests/players/order.rs"]
mod tests;
