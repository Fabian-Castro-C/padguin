use std::os::unix::net::UnixDatagram;
use std::thread::{self, JoinHandle};

use super::*;

#[test]
fn parses_a_characteristic_page() {
    let mut rsp = vec![READ_BY_TYPE_RSP, 21, 0x09, 0x00, 0x10, 0x0A, 0x00];
    rsp.extend([7; 16]);
    let page = parse_characteristics(&rsp);
    assert_eq!(page.len(), 1);
    assert_eq!((page[0].declaration, page[0].value), (9, 10));
    assert_eq!(find(&page, &[7; 16]).unwrap(), 10);
    assert!(find(&page, &[8; 16]).is_err());
}

#[test]
fn ignores_malformed_pages() {
    assert!(parse_characteristics(&[READ_BY_TYPE_RSP]).is_empty());
    assert!(parse_characteristics(&[READ_BY_TYPE_RSP, 0, 1, 2]).is_empty());
}

/// Connects to a controller that gives these answers, one list per request.
fn client(answers: Vec<Vec<Vec<u8>>>) -> (Client, JoinHandle<UnixDatagram>) {
    let (ours, theirs) = UnixDatagram::pair().unwrap();
    let controller = thread::spawn(move || {
        let mtu = vec![vec![MTU_RSP, 247, 0]];
        for packets in [vec![mtu], answers].concat() {
            theirs.recv(&mut [0; 512]).unwrap();
            for packet in packets {
                theirs.send(&packet).unwrap();
            }
        }
        // Handed back so that the link stays open.
        theirs
    });
    let socket = std::os::fd::OwnedFd::from(ours).into();
    (Client::new(socket).unwrap(), controller)
}

#[test]
fn a_refusal_does_not_break_the_link() {
    let report = |n| vec![NOTIFICATION, 0x0A, 0, n];
    let refusal = vec![ERROR_RSP, READ_REQ, 0x0E, 0, READ_NOT_PERMITTED];
    let (mut client, _controller) = client(vec![vec![report(1), refusal, report(2)]]);
    assert_eq!(client.read(0x0E).unwrap(), None);
    // Reports that came meanwhile are not lost.
    for n in [1, 2] {
        let deadline = Instant::now() + Duration::from_secs(1);
        assert_eq!(client.next_notification(deadline).unwrap().data, [n]);
    }
}

#[test]
fn reads_what_the_peer_allows() {
    let (mut client, _controller) = client(vec![vec![vec![READ_RSP, 7, 8]]]);
    assert_eq!(client.read(0x0E).unwrap(), Some(vec![7, 8]));
}
