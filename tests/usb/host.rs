use std::io::Read;

use super::*;
use crate::usb::wire::{self, Message};

fn host() -> (Host, UnixStream) {
    let (ours, kernels) = UnixStream::pair().unwrap();
    (Host::new(ours), kernels)
}

/// The host wants up to `room` bytes from endpoint 0x82.
fn wants(id: u8, room: u8) -> Transfer {
    let mut message = [0; 48];
    (message[3], message[7], message[15]) = (1, id, 1);
    (message[19], message[27]) = (2, room);
    match wire::read(&mut &message[..]).unwrap() {
        Message::Transfer(transfer) => transfer,
        Message::Cancel { .. } => panic!("not a transfer"),
    }
}

fn received(kernel: &mut UnixStream) -> Vec<u8> {
    let mut header = [0; 48];
    kernel.read_exact(&mut header).unwrap();
    let mut data = vec![0; header[27].into()];
    kernel.read_exact(&mut data).unwrap();
    data
}

#[test]
fn long_messages_take_more_than_one_transfer() {
    let (mut host, mut kernel) = host();
    let message: Vec<u8> = (0..80).collect();
    host.push(0x82, message.clone()).unwrap();
    host.push(0x82, vec![1]).unwrap();
    for id in 1..=3 {
        host.ask(wants(id, 64)).unwrap();
    }
    assert_eq!(received(&mut kernel), message[..64]);
    assert_eq!(received(&mut kernel), message[64..]);
    assert_eq!(received(&mut kernel), [1]);
}

#[test]
fn new_reports_replace_the_old_ones() {
    let (mut host, mut kernel) = host();
    host.update(0x82, &[[1; 64]]).unwrap();
    host.update(0x82, &[[2; 64], [3; 64]]).unwrap();
    for id in 1..=3 {
        host.ask(wants(id, 64)).unwrap();
    }
    assert!(host.cancel(3));
    assert!(!host.cancel(3));
    host.ask(wants(4, 64)).unwrap();
    host.update(0x82, &[[4; 64]]).unwrap();
    for number in 2..=4 {
        assert_eq!(received(&mut kernel), [number; 64]);
    }
}
