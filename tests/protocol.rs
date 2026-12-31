use super::*;

#[test]
fn uuids_are_little_endian() {
    assert_eq!(UUID_INPUT[0], 0xd2);
    assert_eq!(UUID_INPUT[15], 0xab);
}

#[test]
fn unpacks_12_bit_pairs() {
    assert_eq!(pair_of_u12([0x23, 0x61, 0x45]), (0x123, 0x456));
    assert_eq!(u12_pair_at(&[0; 3], 1), None);
}
