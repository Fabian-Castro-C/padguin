use super::*;

fn descriptors() -> Descriptors {
    Descriptors {
        device: vec![18, 1],
        configuration: configuration(1, &[&[1, 2], &[3]]),
        strings: vec!["Añ".into()],
        report: &[5, 6],
    }
}

fn ask(kind: u8, request: u8, value: u16) -> Option<Vec<u8>> {
    let [low, high] = value.to_le_bytes();
    let setup = Setup::parse([kind, request, low, high, 0, 0, 255, 0]);
    assert!(setup.is_standard());
    descriptors().answer(&setup)
}

#[test]
fn introduces_itself() {
    assert_eq!(ask(0x80, 6, 0x0100).unwrap(), [18, 1]);
    assert_eq!(
        ask(0x80, 6, 0x0200).unwrap(),
        [9, 2, 12, 0, 1, 1, 0, 0xC0, 0xFA, 1, 2, 3]
    );
    assert_eq!(ask(0x81, 6, 0x2200).unwrap(), [5, 6]);
    // It has no other speed to describe.
    assert_eq!(ask(0x80, 6, 0x0600), None);
}

#[test]
fn has_names() {
    assert_eq!(ask(0x80, 6, 0x0300).unwrap(), [4, 3, 0x09, 0x04]);
    assert_eq!(ask(0x80, 6, 0x0301).unwrap(), [6, 3, b'A', 0, 0xF1, 0]);
    assert_eq!(ask(0x80, 6, 0x0302), None);
}

#[test]
fn accepts_being_configured() {
    assert_eq!(ask(0x00, 9, 1), Some(vec![]));
    assert_eq!(ask(0x01, 11, 1), Some(vec![]));
    assert_eq!(ask(0x80, 0, 0), Some(vec![0, 0]));
    assert_eq!(ask(0x00, 0x33, 0), None);
}
