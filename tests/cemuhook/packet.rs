use super::*;

/// Made with another implementation, like what Dolphin sends to list the slots.
const LIST: &str =
    "44 53 55 43 e9 03 0c 00 6a c4 74 2c 44 33 22 11 01 00 10 00 04 00 00 00 00 01 02 03";

fn bytes(hex: &str) -> Vec<u8> {
    let byte = |b| u8::from_str_radix(b, 16).unwrap();
    hex.split(' ').map(byte).collect()
}

/// What a program would send.
pub fn from_client(kind: u32, contents: &[u8]) -> Vec<u8> {
    let mut packet = seal(7, kind, contents);
    packet[..4].copy_from_slice(FROM_CLIENT);
    sign(packet)
}

fn sign(mut packet: Vec<u8>) -> Vec<u8> {
    let checksum = checksum(&packet).to_le_bytes();
    packet[CHECKSUM].copy_from_slice(&checksum);
    packet
}

#[test]
fn the_checksum_is_the_usual_one() {
    assert_eq!(crc32(b"123456789".iter().copied()), 0xCBF4_3926);
}

#[test]
fn opens_what_programs_send() {
    let contents = [4, 0, 0, 0, 0, 1, 2, 3];
    assert_eq!(open(&bytes(LIST)), Some((0x10_0001, &contents[..])));
    // Anything after the message does not matter.
    let longer = [bytes(LIST), vec![9; 5]].concat();
    assert_eq!(open(&longer), Some((0x10_0001, &contents[..])));
}

#[test]
fn seals_what_programs_expect() {
    let expected = "44 53 55 53 e9 03 08 00 6e a8 3a a2 44 33 22 11 00 00 10 00 e9 03 00 00";
    let packet = seal(0x1122_3344, 0x10_0000, &[0xE9, 0x03, 0, 0]);
    assert_eq!(packet, bytes(expected));
}

#[test]
fn rejects_damaged_messages() {
    let good = bytes(LIST);
    for i in 0..good.len() {
        let mut bad = good.clone();
        bad[i] ^= 0x10;
        assert_eq!(open(&bad), None, "byte {i}");
        assert_eq!(open(&good[..i]), None, "{i} bytes");
    }
}

#[test]
fn rejects_messages_that_are_not_for_it() {
    let change = |at: usize, new: &[u8]| {
        let mut packet = bytes(LIST);
        packet[at..at + new.len()].copy_from_slice(new);
        sign(packet)
    };
    assert!(open(&change(4, &1000u16.to_le_bytes())).is_some());
    assert_eq!(open(&change(4, &1002u16.to_le_bytes())), None);
    assert_eq!(open(&change(0, FROM_SERVER)), None);
    // Too short to say what it is.
    assert_eq!(open(&change(6, &3u16.to_le_bytes())), None);
    assert_eq!(open(&change(6, &u16::MAX.to_le_bytes())), None);
}
