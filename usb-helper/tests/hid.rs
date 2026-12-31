use super::*;

#[test]
fn describes_the_interface() {
    let bytes = interface(3, &[0; 0x123], [0x84, 0x03], 6);
    assert_eq!(bytes[..9], [9, 4, 3, 0, 2, 3, 0, 0, 0]);
    assert_eq!(bytes[9..18], [9, 0x21, 0x11, 1, 0, 1, 0x22, 0x23, 0x01]);
    assert_eq!(bytes[18..25], [7, 5, 0x84, 3, 64, 0, 6]);
    assert_eq!(bytes[25..], [7, 5, 0x03, 3, 64, 0, 6]);
}
