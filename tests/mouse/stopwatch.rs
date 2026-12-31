use super::*;

#[test]
fn counts_from_one_report_to_the_next() {
    let mut stopwatch = Stopwatch::default();
    let laps = [1000, 1008, 1008, 1023].map(|clock| stopwatch.lap(clock));
    assert_eq!(laps, [0.0, 0.008, 0.0, 0.015]);
}

#[test]
fn ignores_long_pauses_and_other_clocks() {
    let mut stopwatch = Stopwatch::default();
    let laps = [5000, 9000, 40, 48].map(|clock| stopwatch.lap(clock));
    assert_eq!(laps, [0.0, 0.0, 0.0, 0.008]);
}

#[test]
fn survives_the_clock_wrapping_around() {
    let mut stopwatch = Stopwatch::default();
    stopwatch.lap(u32::MAX - 3);
    assert_eq!(stopwatch.lap(4), 0.008);
}
