use super::*;

#[test]
fn packs_both_axes() {
    assert_eq!(pack(0xABC, 0x123), [0xBC, 0x3A, 0x12]);
    assert_eq!(encode(Stick { x: 1.0, y: -1.0 }), pack(0xF00, 0x100));
}
