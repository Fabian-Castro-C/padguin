use super::*;

const ALL: [bool; SLOTS] = [true; SLOTS];
const FIRST: [bool; SLOTS] = [true, false, false, false];
const LAST: [bool; SLOTS] = [false, false, false, true];

fn address(port: u16) -> SocketAddr {
    ([127, 0, 0, 1], port).into()
}

/// The ports of those who want to know about a slot, and the numbers they get.
fn who(clients: &mut Clients, slot: usize, now: Instant) -> Vec<(u16, u32)> {
    let clients = clients.of(slot, now);
    clients.map(|(a, number)| (a.port(), number)).collect()
}

#[test]
fn each_one_gets_what_it_asked_for() {
    let now = Instant::now();
    let mut clients = Clients::default();
    clients.subscribe(address(1), FIRST, now);
    clients.subscribe(address(2), ALL, now);
    assert_eq!(who(&mut clients, 0, now), [(1, 1), (2, 1)]);
    assert_eq!(who(&mut clients, 3, now), [(2, 2)]);
    // Asking for another slot does not cancel the first one.
    clients.subscribe(address(1), LAST, now);
    assert_eq!(who(&mut clients, 0, now), [(1, 2), (2, 3)]);
    assert_eq!(who(&mut clients, 3, now), [(1, 3), (2, 4)]);
}

#[test]
fn forgets_those_that_stop_asking() {
    let start = Instant::now();
    let later = |seconds| start + Duration::from_secs(seconds);
    let mut clients = Clients::default();
    clients.subscribe(address(1), ALL, start);
    clients.subscribe(address(1), FIRST, later(3));
    assert_eq!(who(&mut clients, 1, later(4)).len(), 1);
    assert_eq!(who(&mut clients, 1, later(5)), []);
    assert_eq!(who(&mut clients, 0, later(7)).len(), 1);
    assert_eq!(who(&mut clients, 0, later(8)), []);
}

#[test]
fn there_is_a_limit() {
    let start = Instant::now();
    let mut clients = Clients::default();
    for port in 0..100 {
        clients.subscribe(address(port), ALL, start);
    }
    assert_eq!(who(&mut clients, 0, start).len(), MOST);
    // Those already there can keep asking, and leave their place when they stop.
    let later = start + Duration::from_secs(4);
    clients.subscribe(address(0), ALL, later);
    clients.subscribe(address(99), ALL, later);
    assert_eq!(who(&mut clients, 0, later).len(), MOST);
    let much_later = start + Duration::from_secs(6);
    clients.subscribe(address(99), ALL, much_later);
    assert_eq!(who(&mut clients, 0, much_later), [(0, 3), (99, 1)]);
}
