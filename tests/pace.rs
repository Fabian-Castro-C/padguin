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

#[test]
fn a_meter_tells_only_changes() {
    let mut meter = Meter::default();
    let mut now = Instant::now();
    let mut news = |gap: u64, reports: usize| -> Vec<u16> {
        let mut count = || {
            now += Duration::from_micros(gap);
            meter.count(now)
        };
        (0..reports).filter_map(|_| count()).collect()
    };
    assert_eq!(news(7500, 200), []);
    assert_eq!(news(7500, 1000), [133]);
    assert_eq!(news(15000, 1000).last(), Some(&67));
}
