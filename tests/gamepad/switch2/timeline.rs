use super::*;

#[test]
fn there_is_a_measurement_every_4_ms() {
    let mut timeline = Timeline::default();
    timeline.advance(1000);
    let clocks = (1..=400).map(|i| 1000 + i * 15 / 2);
    let times: Vec<u32> = clocks.flat_map(|clock| timeline.advance(clock)).collect();
    assert_eq!(times.len(), 750);
    assert!(times.windows(2).all(|pair| pair[1] - pair[0] == 4000));
    assert_eq!(times.last(), Some(&4_000_000));
}

#[test]
fn a_change_between_measurements_brings_none() {
    let mut timeline = Timeline::default();
    assert_eq!(timeline.advance(40), [40_000]);
    assert_eq!(timeline.advance(43), [NOTHING_NEW]);
    assert_eq!(timeline.advance(44), [44_000]);
}

#[test]
fn does_not_make_up_for_long_pauses() {
    let mut timeline = Timeline::default();
    timeline.advance(40);
    assert_eq!(timeline.advance(4000), [4_000_000]);
    // Another controller, with its own clock.
    assert_eq!(timeline.advance(8), [8000]);
}
