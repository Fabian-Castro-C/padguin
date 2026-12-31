//! What programs ask for.

use super::{SLOTS, answer, packet};

pub const VERSION: u32 = 0x10_0000;
pub const SLOT: u32 = 0x10_0001;
pub const DATA: u32 = 0x10_0002;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// The newest version of the protocol that Padguin knows.
    Version,
    /// Whether there is someone in each of these slots.
    Slots(Vec<usize>),
    /// To know for a while what the players in some slots do.
    Data([bool; SLOTS]),
}

impl Request {
    /// Returns `None` for anything that is not a valid request.
    pub fn parse(message: &[u8]) -> Option<Self> {
        let (kind, contents) = packet::open(message)?;
        match kind {
            VERSION => Some(Self::Version),
            SLOT => slots(contents).map(Self::Slots),
            DATA => data(contents).map(Self::Data),
            _ => None,
        }
    }
}

fn slots(contents: &[u8]) -> Option<Vec<usize>> {
    let (count, slots) = contents.split_first_chunk()?;
    let count = usize::try_from(i32::from_le_bytes(*count)).ok()?;
    let slots = slots.get(..count).filter(|_| count <= SLOTS)?;
    let slots: Vec<_> = slots.iter().map(|&slot| usize::from(slot)).collect();
    slots.iter().all(|&slot| slot < SLOTS).then_some(slots)
}

fn data(contents: &[u8]) -> Option<[bool; SLOTS]> {
    const BY_SLOT: u8 = 1;
    const BY_ADDRESS: u8 = 2;
    let [flags, slot, address @ ..] = *contents.first_chunk::<8>()?;
    let is_wanted = |i| {
        flags == 0
            || flags & BY_SLOT != 0 && usize::from(slot) == i
            || flags & BY_ADDRESS != 0 && address == answer::address(i)
    };
    let wanted = std::array::from_fn(is_wanted);
    wanted.contains(&true).then_some(wanted)
}

#[cfg(test)]
#[path = "../../tests/cemuhook/request.rs"]
mod tests;
