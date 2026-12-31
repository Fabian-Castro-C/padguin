use super::*;

#[test]
fn adds_and_takes_away() {
    let one = toggle("", "ZL").unwrap();
    assert_eq!(one, "ZL");
    let two = toggle(&one, "L").unwrap();
    assert!(includes(&two, "L") && includes(&two, "ZL"));
    // The order in which they are chosen does not matter.
    assert_eq!(Some(two.clone()), toggle("L", "ZL"));
    let click = toggle(&two, "LeftClick").unwrap();
    assert!(includes(&click, "LeftClick") && includes(&click, "L"));
    assert_eq!(toggle(&click, "LeftClick"), Some(two.clone()));
    assert_eq!(toggle(&two, "L").as_deref(), Some("ZL"));
    assert_eq!(toggle("ZL", "ZL"), None);
}

#[test]
fn starts_over_from_a_button_that_does_nothing() {
    assert!(!includes("none", "none"));
    assert_eq!(toggle("none", "A").as_deref(), Some("A"));
}

#[test]
fn does_not_confuse_similar_names() {
    assert!(!includes("ZL+Left", "L"));
    assert!(!includes("LeftClick", "Left"));
}
