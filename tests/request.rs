use super::*;

#[test]
fn survives_the_trip() {
    for request in [
        Request::Status,
        Request::Join(None),
        Request::Join(Some((1, 2))),
        Request::Split(None),
        Request::Split(Some(3)),
        Request::Move(2, 1),
        Request::Mode(Mode::Xbox360, None),
        Request::Mode(Mode::Ps5, Some(2)),
        Request::Vibration(Percent::new(70).unwrap()),
        Request::Cemuhook(true),
        Request::Cemuhook(false),
        Request::Pair(None),
        Request::Pair(Some(1)),
        Request::Find(2, Percent::new(40).unwrap()),
        Request::Disconnect(3),
    ] {
        let line = request.encode();
        let words: Vec<&str> = line.split(' ').collect();
        assert_eq!(Request::parse(&words), Some(request));
    }
}

#[test]
fn rejects_what_makes_no_sense() {
    for bad in [
        &["join", "1"][..],
        &["split", "x"],
        &["split", "-1"],
        &["move", "1"],
        &["mode"],
        &["mode", "wii"],
        &["status", "1"],
        &["find"],
        &["find", "1", "101"],
        &["disconnect"],
        &["vibration", "101"],
        &["vibration", "-1"],
        &["cemuhook"],
        &["cemuhook", "maybe"],
        &[],
    ] {
        assert_eq!(Request::parse(bad), None);
    }
}
