use super::*;

#[test]
fn matches_the_kernel_struct_size() {
    assert_eq!(size_of::<SockaddrL2>(), 14);
}

#[test]
fn parses_addresses() {
    let address = Address::parse("AA:BB:CC:00:11:22", false).unwrap();
    assert_eq!(address.bytes, [0xAA, 0xBB, 0xCC, 0x00, 0x11, 0x22]);
    assert_eq!(address.to_string(), "AA:BB:CC:00:11:22");
    assert_eq!(
        address.to_sockaddr().bdaddr,
        [0x22, 0x11, 0x00, 0xCC, 0xBB, 0xAA]
    );
    assert_eq!(Address::parse("AA:BB", false), None);
    assert_eq!(Address::parse("AA:BB:CC:00:11:22:33", false), None);
}
