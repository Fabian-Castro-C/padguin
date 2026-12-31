use super::*;

fn peer() -> Peer {
    Peer::parse("AA:BB:CC:01:02:03", "public").unwrap()
}

#[test]
fn parses_only_exact_addresses() {
    assert_eq!(peer().address, [0x03, 0x02, 0x01, 0xCC, 0xBB, 0xAA]);
    assert!(Peer::parse("AA:BB:CC:01:02:03", "random").unwrap().random);
    for bad in [
        "",
        "AA:BB",
        "AA:BB:CC:01:02:03:04",
        "AA:BB:CC:01:02:+3",
        "A:BB:CC:01:02:03",
    ] {
        assert_eq!(Peer::parse(bad, "public"), None, "{bad}");
    }
    assert_eq!(Peer::parse("AA:BB:CC:01:02:03", "other"), None);
}

#[test]
fn frames_the_extended_request() {
    let request = peer().extended_request();
    let expected = [
        0x01, 0x43, 0x20, 26, 0, 0, 0, 0x03, 0x02, 0x01, 0xCC, 0xBB, 0xAA, 1, 0x60, 0, 0x60, 0, 6,
        0, 6, 0, 0, 0, 200, 0, 0, 0, 0, 0,
    ];
    assert_eq!(request.packet, expected);
}

#[test]
fn frames_the_legacy_request() {
    let request = peer().legacy_request();
    let expected = [
        0x01, 0x0D, 0x20, 25, 0x60, 0, 0x60, 0, 0, 0, 0x03, 0x02, 0x01, 0xCC, 0xBB, 0xAA, 0, 6, 0,
        6, 0, 0, 0, 200, 0, 0, 0, 0, 0,
    ];
    assert_eq!(request.packet, expected);
}

#[test]
fn frames_the_cancel_request() {
    assert_eq!(cancel(), [0x01, 0x0E, 0x20, 0]);
}
