use super::*;

#[test]
fn names_what_is_pressed() {
    assert_eq!(Buttons(0x0200_0008).names(), ["A", "GL"]);
    assert!(Buttons::default().names().is_empty());
}

#[test]
fn contains_needs_every_bit() {
    let held = Buttons(Buttons::A.0 | Buttons::B.0);
    assert!(held.contains(Buttons::A));
    assert!(!held.contains(Buttons::X));
    assert!(!Buttons::A.contains(held));
}
