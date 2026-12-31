use super::*;

#[test]
fn accepts_only_shares_of_a_whole() {
    assert_eq!(Percent::parse("80"), Percent::new(80));
    assert_eq!(Percent::parse("80%"), Percent::new(80));
    for bad in ["101", "-1", "", "x", "300"] {
        assert_eq!(Percent::parse(bad), None);
    }
}

#[test]
fn takes_a_share() {
    let half = Percent::new(50).unwrap();
    assert_eq!(half.of(u16::MAX), 32767);
    assert_eq!(Percent::FULL.of(u16::MAX), u16::MAX);
}
