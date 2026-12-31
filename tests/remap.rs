use super::*;

fn remap(text: &str) -> Remap {
    toml_edit::de::from_str(text).unwrap()
}

#[test]
fn does_nothing_by_default() {
    let held = Buttons::GL | Buttons::A;
    assert_eq!(Remap::default().apply(held), held);
}

#[test]
fn replaces_buttons() {
    let remap = remap("GL = 'L3'\nA = 'B'\nB = 'A'\nC = 'none'\nGR = 'L + zl'");
    for (held, expected) in [
        (Buttons::GL, Buttons::LEFT_STICK),
        // Swapping must not press both.
        (Buttons::A, Buttons::B),
        (Buttons::B, Buttons::A),
        (Buttons::C, Buttons::default()),
        (
            Buttons::GR | Buttons::X,
            Buttons::L | Buttons::ZL | Buttons::X,
        ),
    ] {
        assert_eq!(remap.apply(held), expected);
    }
}

#[test]
fn later_changes_win() {
    let general = remap("GL = 'A'\nGR = 'B'");
    let game = remap("gl = 'X'");
    let both = general.with(&game);
    assert_eq!(both.apply(Buttons::GL), Buttons::X);
    assert_eq!(both.apply(Buttons::GR), Buttons::B);
}

#[test]
fn buttons_can_click() {
    let remap = remap("GL = 'LeftClick'\nGR = 'a+rightclick'");
    let held = Buttons::GL | Buttons::GR | Buttons::X;
    assert_eq!(remap.apply(held), Buttons::A | Buttons::X);
    assert_eq!(remap.clicks(held), Clicks::LEFT | Clicks::RIGHT);
    assert_eq!(remap.clicks(Buttons::X), Clicks::default());
    assert!(remap.has_clicks());
    assert!(!Remap::default().has_clicks());
}
