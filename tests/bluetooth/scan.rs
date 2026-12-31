use super::*;

#[test]
fn reads_the_adapter_index() {
    assert_eq!(adapter_index("/org/bluez/hci0"), Some(0));
    assert_eq!(adapter_index("/org/bluez/hci12"), Some(12));
    assert_eq!(adapter_index("/org/bluez"), None);
}
