use super::*;
use crate::protocol::vibration::Rumble;

fn vibration(strong: u16) -> Vibration {
    Rumble { strong, weak: 0 }.into()
}

#[test]
fn pulses_twice_and_returns_to_the_game() {
    let start = Instant::now();
    let mut shaker = Shaker {
        wanted: vibration(5),
        ..Shaker::default()
    };
    assert_eq!(shaker.now(start), vibration(5));
    shaker.shake(vibration(9), start);
    let expected = [(0, 9), (170, 9), (200, 0), (300, 9), (460, 9), (480, 5)];
    for (ms, strong) in expected {
        let now = start + Duration::from_millis(ms);
        assert_eq!(shaker.now(now), vibration(strong), "after {ms} ms");
    }
}
