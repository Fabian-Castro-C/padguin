use super::*;

#[test]
fn only_changes_are_news() {
    let mut problems = Problems::default();
    assert!(!problems.set(Part::Mouse, None));
    assert!(problems.set(Part::Mouse, Some("no access")));
    assert!(!problems.set(Part::Mouse, Some("no access")));
    assert!(problems.set(Part::Radio, Some("off")));
    assert_eq!(problems.list(), ["off", "no access"]);
    assert!(problems.set(Part::Mouse, Some("gone")));
    assert!(problems.set(Part::Mouse, None));
    assert_eq!(problems.list(), ["off"]);
}
