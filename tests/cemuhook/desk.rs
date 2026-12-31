use std::time::Duration;

use super::*;
use crate::cemuhook::packet::tests::from_client;
use crate::protocol::motion::Motion;

const ALL: [u8; 8] = [0; 8];

fn program() -> SocketAddr {
    ([127, 0, 0, 1], 5000).into()
}

/// Someone who follows everybody.
fn followed() -> (Desk, Instant) {
    let (mut desk, now) = (Desk::default(), Instant::now());
    let reply = desk.answer(&from_client(request::DATA, &ALL), program(), now);
    // Cemu asks again after each message, so this one must not get any.
    assert!(reply.is_empty());
    (desk, now)
}

fn at(clock: u32) -> State {
    State {
        motion: Motion {
            clock,
            ..Motion::default()
        },
        ..State::default()
    }
}

/// The slot of each message, whether someone is there, and the time.
fn read(letters: &[Letter]) -> Vec<(u8, u8, u64)> {
    let read = |(address, message): &Letter| {
        assert_eq!((*address, message.len()), (program(), 100));
        let micros = message[68..76].try_into().unwrap();
        (message[20], message[31], u64::from_le_bytes(micros))
    };
    letters.iter().map(read).collect()
}

#[test]
fn nobody_gets_what_they_did_not_ask_for() {
    let (mut desk, now) = (Desk::default(), Instant::now());
    desk.arrive(1, 10);
    assert!(desk.moved(10, &at(0), now).is_empty());
    let first = from_client(request::DATA, &[1, 0, 0, 0, 0, 0, 0, 0]);
    desk.answer(&first, program(), now);
    desk.arrive(2, 20);
    assert_eq!(desk.moved(10, &at(8), now).len(), 1);
    assert!(desk.moved(20, &at(8), now).is_empty());
    assert!(desk.moved(30, &at(8), now).is_empty());
    let later = now + Duration::from_secs(6);
    assert!(desk.moved(10, &at(16), later).is_empty());
    desk.answer(&first, program(), later);
    desk.forget_clients();
    assert!(desk.moved(10, &at(24), later).is_empty());
}

#[test]
fn says_which_slots_are_taken() {
    let (mut desk, now) = followed();
    desk.arrive(2, 10);
    let list = from_client(request::SLOT, &[3, 0, 0, 0, 0, 1, 3]);
    let replies = desk.answer(&list, program(), now);
    let states: Vec<_> = replies.iter().map(|r| (r.len(), r[20], r[21])).collect();
    assert_eq!(states, [(32, 0, 0), (32, 1, 2), (32, 3, 0)]);
    let version = desk.answer(&from_client(request::VERSION, &[]), program(), now);
    assert_eq!(version[0][20..], [0xE9, 0x03, 0, 0]);
    assert!(desk.answer(b"DSUC", program(), now).is_empty());
}

#[test]
fn time_never_goes_back() {
    let (mut desk, now) = followed();
    desk.arrive(1, 10);
    let mut time = |pad, clock| read(&desk.moved(pad, &at(clock), now))[0].2;
    assert_eq!(time(10, 5000), 0);
    assert_eq!(time(10, 5008), 8000);
    // The other half of a pair moved, but not this one.
    assert_eq!(time(10, 5008), 8000);
    // Another controller, with its own clock.
    assert_eq!(time(10, 70), 8000);
    assert_eq!(time(10, 77), 15000);
}

#[test]
fn a_new_gamepad_replaces_the_old_one() {
    let (mut desk, now) = followed();
    desk.arrive(1, 10);
    desk.moved(10, &at(0), now);
    desk.moved(10, &at(8), now);
    desk.arrive(1, 11);
    assert!(desk.leave(10, now).is_empty());
    assert!(desk.moved(10, &at(16), now).is_empty());
    assert_eq!(read(&desk.moved(11, &at(16), now)), [(0, 1, 16000)]);
    assert_eq!(read(&desk.leave(11, now)), [(0, 0, 16000)]);
    assert!(desk.leave(11, now).is_empty());
}

#[test]
fn there_is_only_room_for_four() {
    let (mut desk, now) = followed();
    for player in 0..=6 {
        desk.arrive(player, player as PadId + 10);
    }
    let shown = (10..=16).filter(|&pad| !desk.moved(pad, &at(0), now).is_empty());
    assert_eq!(shown.collect::<Vec<_>>(), [11, 12, 13, 14]);
}
