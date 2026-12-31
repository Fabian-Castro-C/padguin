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

#[test]
fn finds_buttons_by_name() {
    for (name, button) in [
        ("GL", Buttons::GL),
        ("zr", Buttons::ZR),
        ("L3", Buttons::LEFT_STICK),
        ("rstick", Buttons::RIGHT_STICK),
        ("LeftSL", Buttons::LEFT_SL),
    ] {
        assert_eq!(Buttons::parse(name), Some(button));
    }
    for bad in ["", "Q", "A+B", " A"] {
        assert_eq!(Buttons::parse(bad), None);
    }
}

#[test]
fn every_name_is_unique() {
    let mut names: Vec<_> = Buttons::ALL.iter().chain(&ALIASES).map(|b| b.1).collect();
    names.sort_unstable();
    let count = names.len();
    names.dedup();
    assert_eq!(names.len(), count);
}
