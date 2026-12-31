use super::*;

#[test]
fn measures_pace() {
    let mut gaps = vec![Duration::from_millis(10); 99];
    gaps.push(Duration::from_millis(110));
    let pace = Pace::of(gaps).unwrap();
    assert!((pace.hz - 90.9).abs() < 0.1);
    assert_eq!(pace.median, Duration::from_millis(10));
    assert_eq!(pace.max, Duration::from_millis(110));
}

#[test]
fn needs_at_least_one_gap() {
    assert_eq!(Pace::of(Vec::new()), None);
}
