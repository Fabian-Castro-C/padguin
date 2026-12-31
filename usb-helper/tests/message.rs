use std::fmt::Debug;

use super::*;

/// Several in a row, so that each must end where the next one starts.
fn survive<T: PartialEq + Debug>(
    messages: &[T],
    write: impl Fn(&T, &mut Vec<u8>) -> io::Result<()>,
    read: impl Fn(&mut &[u8]) -> io::Result<T>,
) {
    let mut bytes = Vec::new();
    for message in messages {
        write(message, &mut bytes).unwrap();
    }
    let mut rest = &bytes[..];
    for message in messages {
        assert_eq!(read(&mut rest).unwrap(), *message);
    }
    let end = read(&mut rest).unwrap_err();
    assert_eq!(end.kind(), io::ErrorKind::UnexpectedEof);
}

#[test]
fn events_arrive_as_they_were() {
    let setup = [0xA1, 1, 9, 3, 3, 0, 20, 0];
    survive(
        &[
            Event::Ready,
            Event::Request {
                id: 70_000,
                setup,
                data: vec![1, 2],
            },
            Event::Request {
                id: 1,
                setup,
                data: vec![],
            },
            Event::Received {
                endpoint: 3,
                data: vec![7; 4000],
            },
            Event::StreamEnded,
        ],
        |event, to| event.write(to),
        |from| Event::read(from),
    );
}

#[test]
fn orders_arrive_as_they_were() {
    survive(
        &[
            Order::Answer { id: 5, data: None },
            Order::Answer {
                id: 6,
                data: Some(vec![]),
            },
            Order::Update {
                endpoint: 0x84,
                reports: vec![[1; 64], [2; 64]],
            },
            Order::Push {
                endpoint: 0x82,
                message: vec![3],
            },
        ],
        |order, to| order.write(to),
        |from| Order::read(from),
    );
}

#[test]
fn refuses_nonsense() {
    let refused = |bytes: &[u8]| Order::read(&mut &bytes[..]).unwrap_err().kind();
    // An event is not an order.
    let mut event = Vec::new();
    Event::StreamEnded.write(&mut event).unwrap();
    assert_eq!(refused(&event), io::ErrorKind::InvalidData);
    // Half a report.
    let half = [&[UPDATE, 0x84, 0, 0, 0, 0, 32, 0, 0, 0][..], &[0; 32]].concat();
    assert_eq!(refused(&half), io::ErrorKind::InvalidData);
    // Too long to be true.
    let long = [PUSH, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF];
    assert_eq!(refused(&long), io::ErrorKind::InvalidData);
}
