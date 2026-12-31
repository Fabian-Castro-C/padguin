use super::*;

#[test]
fn falls_back_only_to_what_works() {
    assert_eq!(instead_of(|_| true), Some(Mode::Xbox360));
    let no_xbox = |mode| !matches!(mode, Mode::Xbox360 | Mode::XboxOne);
    assert_eq!(instead_of(no_xbox), Some(Mode::Ps5));
    assert_eq!(
        instead_of(|mode| mode == Mode::Switch2),
        Some(Mode::Switch2)
    );
    assert_eq!(instead_of(|_| false), None);
}
