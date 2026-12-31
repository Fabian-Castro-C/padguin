use std::io::{Read, Write};
use std::thread::{self, JoinHandle};

use padguin_usb::model::Model;

use super::*;

/// The test plays both the kernel and Padguin.
struct Ends {
    kernel: UnixStream,
    padguin: UnixStream,
    bridge: JoinHandle<io::Result<()>>,
}

fn plug() -> Ends {
    let (kernel, theirs) = UnixStream::pair().unwrap();
    let (padguin, ours) = UnixStream::pair().unwrap();
    for end in [&kernel, &padguin] {
        end.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    }
    let bridge = thread::spawn(move || serve(theirs, ours, &Model::DualSense.descriptors()));
    Ends {
        kernel,
        padguin,
        bridge,
    }
}

fn message(words: [u32; 10], rest: &[u8]) -> Vec<u8> {
    let words = words.iter().flat_map(|w| w.to_be_bytes());
    words.chain(rest.iter().copied()).collect()
}

impl Ends {
    fn ask(&mut self, id: u32, endpoint: u32, size: u32, setup: [u8; 8]) {
        let message = message([1, id, 1, 1, endpoint, 0, size, 0, 0, 0], &setup);
        self.kernel.write_all(&message).unwrap();
    }

    /// Returns the message, the status and the data of an answer.
    fn answer(&mut self, size: usize) -> (u32, i32, Vec<u8>) {
        let mut bytes = vec![0; 48 + size];
        self.kernel.read_exact(&mut bytes).unwrap();
        let word = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
        (word(4), word(20) as i32, bytes[48..].to_vec())
    }

    fn cancel(&mut self, id: u32, target: u32) {
        let message = message([2, id, 1, 0, 0, target, 0, 0, 0, 0], &[0; 8]);
        self.kernel.write_all(&message).unwrap();
    }

    fn event(&mut self) -> Event {
        Event::read(&mut self.padguin).unwrap()
    }

    fn order(&mut self, order: Order) {
        order.write(&mut self.padguin).unwrap();
    }
}

#[test]
fn says_what_it_is_without_asking_padguin() {
    let mut ends = plug();
    ends.ask(1, 0, 18, [0x80, 6, 0, 1, 0, 0, 18, 0]);
    let (id, status, device) = ends.answer(18);
    assert_eq!((id, status), (1, 0));
    assert_eq!(device[8..12], [0x4C, 0x05, 0xE6, 0x0C]);
    // The first thing that Padguin hears is about something else.
    let setup = [0xA1, 1, 5, 3, 3, 0, 4, 0];
    ends.ask(2, 0, 4, setup);
    let data = vec![];
    assert_eq!(ends.event(), Event::Request { id: 2, setup, data });
}

#[test]
fn an_answer_that_nobody_asked_for_goes_nowhere() {
    let mut ends = plug();
    let other = Order::Answer {
        id: 1,
        data: Some(vec![9; 18]),
    };
    ends.order(other.clone());
    ends.ask(1, 0, 18, [0x80, 6, 0, 1, 0, 0, 18, 0]);
    assert_eq!(ends.answer(18).2[8..10], [0x4C, 0x05]);
    ends.order(other);
    ends.ask(2, 0, 2, [0x80, 0, 0, 0, 0, 0, 2, 0]);
    assert_eq!(ends.answer(2), (2, 0, vec![0, 0]));
}

#[test]
fn padguin_answers_about_the_gamepad() {
    let mut ends = plug();
    let setup = [0xA1, 1, 5, 3, 3, 0, 4, 0];
    for (id, data) in [(1, Some(vec![1, 2, 3, 4, 5])), (2, None)] {
        ends.ask(id, 0, 4, setup);
        assert!(matches!(ends.event(), Event::Request { id: i, .. } if i == id));
        ends.order(Order::Answer { id, data });
    }
    // Never more than the host has room for.
    assert_eq!(ends.answer(4), (1, 0, vec![1, 2, 3, 4]));
    assert_eq!(ends.answer(0), (2, -32, vec![]));

    ends.ask(3, 0, 4, setup);
    ends.event();
    ends.cancel(4, 3);
    assert_eq!(ends.answer(0), (4, -104, vec![]));
}

#[test]
fn commands_get_an_answer_on_another_endpoint() {
    let mut ends = plug();
    for id in [1, 2] {
        let command = [0, 0, 0, 0, 0, 0, 0, 0, id as u8 + 6];
        let command = message([1, id, 1, 0, 2, 0, 1, 0, 0, 0], &command);
        ends.kernel.write_all(&command).unwrap();
        assert_eq!(ends.answer(0), (id, 0, vec![]));
        let data = vec![id as u8 + 6];
        assert_eq!(ends.event(), Event::Received { endpoint: 2, data });
        ends.order(Order::Push {
            endpoint: 0x82,
            message: vec![id as u8],
        });
    }
    // None of them gets lost.
    for id in [3, 4] {
        ends.ask(id, 2, 64, [0; 8]);
        assert_eq!(ends.answer(1), (id, 0, vec![id as u8 - 2]));
    }
}

#[test]
fn reports_wait_for_the_host_and_the_host_for_reports() {
    let mut ends = plug();
    let report = |number| Order::Update {
        endpoint: 0x84,
        reports: vec![[number; 64]],
    };
    // Nobody reads the first one in time.
    ends.order(report(1));
    ends.order(report(2));
    // Both have arrived when this has an answer.
    let setup = [0xA1, 1, 5, 3, 3, 0, 0, 0];
    ends.ask(9, 0, 0, setup);
    ends.event();
    ends.order(Order::Answer { id: 9, data: None });
    assert_eq!(ends.answer(0).0, 9);
    ends.ask(1, 4, 64, [0; 8]);
    assert_eq!(ends.answer(64), (1, 0, vec![2; 64]));

    ends.ask(2, 4, 64, [0; 8]);
    ends.ask(3, 4, 64, [0; 8]);
    ends.cancel(4, 2);
    assert_eq!(ends.answer(0), (4, -104, vec![]));
    ends.order(report(3));
    assert_eq!(ends.answer(64), (3, 0, vec![3; 64]));
}

#[test]
fn streams_take_their_time_and_end() {
    let mut ends = plug();
    let started = Instant::now();
    // 20 packets, one each millisecond, without data.
    let packets = [0; 8 + 20 * 16];
    let stream = message([1, 1, 1, 0, 1, 0, 0, 0, 20, 8], &packets);
    ends.kernel.write_all(&stream).unwrap();
    assert_eq!(ends.answer(20 * 16).0, 1);
    assert!(started.elapsed() >= Duration::from_millis(20));
    let (endpoint, data) = (1, vec![]);
    assert_eq!(ends.event(), Event::Received { endpoint, data });
    assert_eq!(ends.event(), Event::StreamEnded);
}

#[test]
fn ends_with_padguin_and_unplugs_it() {
    let mut ends = plug();
    drop(ends.padguin);
    assert!(ends.bridge.join().unwrap().is_ok());
    assert_eq!(ends.kernel.read(&mut [0; 1]).unwrap(), 0);
}

#[test]
fn ends_well_even_if_padguin_was_not_listening() {
    let mut ends = plug();
    ends.ask(1, 0, 4, [0xA1, 1, 5, 3, 3, 0, 4, 0]);
    // Waits until the event is there, but does not read it.
    ends.ask(2, 0, 2, [0x80, 0, 0, 0, 0, 0, 2, 0]);
    ends.answer(2);
    drop(ends.padguin);
    assert!(ends.bridge.join().unwrap().is_ok());
}

#[test]
fn ends_when_the_kernel_unplugs_it() {
    let ends = plug();
    drop(ends.kernel);
    assert!(ends.bridge.join().unwrap().is_err());
}
