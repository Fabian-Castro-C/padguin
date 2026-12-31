use super::*;

/// Captured from a real Pro Controller 2, without the company ID.
const PAIRING: [u8; 24] = [
    0x01, 0x00, 0x03, 0x7e, 0x05, 0x69, 0x20, 0x00, 0x01, 0x00, 0, 0, 0, 0, 0, 0, 0x0f, 0, 0, 0, 0,
    0, 0, 0,
];

fn with(offset: usize, bytes: &[u8]) -> [u8; 24] {
    let mut data = PAIRING;
    data[offset..offset + bytes.len()].copy_from_slice(bytes);
    data
}

#[test]
fn recognizes_pairing_mode() {
    let ad = Advertisement::parse(&PAIRING).unwrap();
    assert_eq!(ad.model, Model::ProController);
    assert!(ad.is_pairing());
}

#[test]
fn reads_the_host_in_display_order() {
    let data = with(10, &[0x5f, 0x11, 0x85, 0xeb, 0xf1, 0x48]);
    let ad = Advertisement::parse(&data).unwrap();
    assert_eq!(ad.host, Some([0x48, 0xf1, 0xeb, 0x85, 0x11, 0x5f]));
    assert!(!ad.is_pairing());
}

#[test]
fn rejects_foreign_and_truncated_data() {
    assert_eq!(Advertisement::parse(&with(3, &[0x34, 0x12])), None);
    assert_eq!(Advertisement::parse(&with(5, &[0x34, 0x12])), None);
    assert_eq!(Advertisement::parse(&PAIRING[..12]), None);
    assert_eq!(Advertisement::parse(&[]), None);
}
