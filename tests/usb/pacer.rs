use std::time::Duration;

use super::*;
use crate::usb::wire::{self, Message};

/// A stream that lasts `ms` milliseconds.
fn stream(id: u8, ms: usize) -> Transfer {
    let mut message = vec![0; 48 + ms * 16];
    (message[3], message[7], message[35], message[39]) = (1, id, ms as u8, 8);
    match wire::read(&mut &message[..]).unwrap() {
        Message::Transfer(transfer) => transfer,
        Message::Cancel { .. } => panic!("not a transfer"),
    }
}

fn ids(transfers: &[Transfer]) -> Vec<u32> {
    transfers.iter().map(|t| t.id).collect()
}

#[test]
fn takes_as_long_as_the_sound_lasts() {
    let start = Instant::now();
    let after = |ms| start + Duration::from_millis(ms);
    let mut pacer = Pacer::default();
    pacer.play(stream(1, 5), start);
    pacer.play(stream(2, 5), after(1));
    assert_eq!(pacer.next(), Some(after(5)));
    assert_eq!(ids(&pacer.finished(after(4))), []);
    // Being late does not delay the next one.
    assert_eq!(ids(&pacer.finished(after(6))), [1]);
    assert_eq!(pacer.next(), Some(after(10)));
    assert_eq!(ids(&pacer.finished(after(10))), [2]);
    assert_eq!(pacer.next(), None);

    pacer.play(stream(3, 5), after(50));
    assert_eq!(pacer.next(), Some(after(55)));
}

#[test]
fn forgets_what_the_host_cancels() {
    let start = Instant::now();
    let mut pacer = Pacer::default();
    pacer.play(stream(1, 5), start);
    pacer.play(stream(2, 5), start);
    assert!(pacer.cancel(1));
    assert!(!pacer.cancel(1));
    assert_eq!(ids(&pacer.finished(start + Duration::from_secs(1))), [2]);
}
