//! The order of the players in the list.

use padguin::status::Player;

/// Takes an item to another place. Those in between make room.
pub fn reorder<T>(items: &mut [T], from: usize, to: usize) {
    if from < to {
        items[from..=to].rotate_left(1);
    } else {
        items[to..=from].rotate_right(1);
    }
}

/// The same for players, whose numbers stay in order.
pub fn renumber(players: &mut [Player], from: usize, to: usize) {
    let numbers: Vec<_> = players.iter().map(|p| p.number).collect();
    reorder(players, from, to);
    for (player, number) in players.iter_mut().zip(numbers) {
        player.number = number;
    }
}

#[cfg(test)]
#[path = "../tests/order.rs"]
mod tests;
