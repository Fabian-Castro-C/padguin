use super::*;
use crate::cemuhook::packet::tests::from_client;

fn parse(kind: u32, contents: &[u8]) -> Option<Request> {
    Request::parse(&from_client(kind, contents))
}

#[test]
fn asks_about_slots() {
    let slots = |contents: &[u8]| parse(SLOT, contents);
    assert_eq!(parse(VERSION, &[]), Some(Request::Version));
    assert_eq!(
        slots(&[4, 0, 0, 0, 0, 1, 2, 3]),
        Some(Request::Slots(vec![0, 1, 2, 3]))
    );
    // Programs may leave the rest of the list there.
    assert_eq!(
        slots(&[1, 0, 0, 0, 2, 0, 0, 0]),
        Some(Request::Slots(vec![2]))
    );
}

#[test]
fn asks_for_data_by_slot_by_address_or_for_everyone() {
    let data = |flags, slot, address: [u8; 6]| {
        let wanted = parse(DATA, &[&[flags, slot][..], &address].concat());
        wanted.map(|request| match request {
            Request::Data(slots) => slots.map(u8::from),
            other => panic!("{other:?}"),
        })
    };
    let nobody = [0; 6];
    assert_eq!(data(0, 0, nobody), Some([1, 1, 1, 1]));
    assert_eq!(data(1, 2, nobody), Some([0, 0, 1, 0]));
    assert_eq!(data(2, 0, answer::address(1)), Some([0, 1, 0, 0]));
    assert_eq!(data(3, 3, answer::address(1)), Some([0, 1, 0, 1]));
    assert_eq!(data(1, 4, nobody), None);
    assert_eq!(data(2, 0, nobody), None);
    assert_eq!(data(4, 0, nobody), None);
}

#[test]
fn rejects_impossible_requests() {
    for (kind, contents) in [
        (SLOT, &[][..]),
        (SLOT, &[1, 0, 0, 0]),
        (SLOT, &[1, 0, 0, 0, 4]),
        (SLOT, &[5, 0, 0, 0, 0, 0, 0, 0, 0]),
        (SLOT, &[0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0]),
        (DATA, &[0; 7]),
        (0x11_0002, &[0; 10]),
    ] {
        assert_eq!(parse(kind, contents), None, "{kind:x} {contents:?}");
    }
}
