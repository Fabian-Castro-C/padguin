use super::*;

const PEER: [u8; 6] = [1, 2, 3, 4, 5, 6];
const OPCODE: u16 = 0x2043;

fn connected(status: u8, peer: [u8; 6]) -> Event {
    let mut packet = vec![0x04, 0x3E, 31, 0x0A, status, 0x00, 0x02, 0, 0];
    packet.extend(peer);
    packet.extend([0; 19]);
    Event::parse(&packet).unwrap()
}

#[test]
fn parses_events() {
    assert_eq!(
        connected(0, PEER),
        Event::Connected {
            status: 0,
            peer: PEER
        }
    );
    assert_eq!(
        Event::parse(&[0x04, 0x0F, 4, 0x0C, 1, 0x43, 0x20]),
        Some(Event::CommandStatus {
            status: 0x0C,
            opcode: OPCODE
        })
    );
    assert_eq!(Event::parse(&[0x04, 0x3E, 3, 0x0A, 0, 0]), None);
    assert_eq!(Event::parse(&[0x04, 0x05, 4, 0, 0x00, 0x02, 0x3E]), None);
    assert_eq!(Event::parse(&[]), None);
}

#[test]
fn is_open_once_connected_to_the_peer() {
    assert_eq!(
        connected(0, PEER).outcome(OPCODE, PEER),
        Some(Outcome::Open)
    );
    assert_eq!(
        connected(0x02, PEER).outcome(OPCODE, PEER),
        Some(Outcome::Refused(0x02))
    );
    assert_eq!(connected(0, [9; 6]).outcome(OPCODE, PEER), None);
}

#[test]
fn understands_the_reply_to_its_own_command() {
    let reply = |status, opcode| Event::CommandStatus { status, opcode }.outcome(OPCODE, PEER);
    assert_eq!(reply(0x00, OPCODE), None);
    assert_eq!(reply(0x01, OPCODE), Some(Outcome::UnknownCommand));
    assert_eq!(reply(0x0C, OPCODE), Some(Outcome::Refused(0x0C)));
    assert_eq!(reply(0x01, 0x2042), None);
}
