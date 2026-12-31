use super::*;

const HINTS: [Hint; 3] = [("m", "gamepad"), ("M", "for all"), ("q", "close")];

fn text(width: u16) -> Vec<String> {
    lines(&HINTS, width).iter().map(Line::to_string).collect()
}

#[test]
fn every_key_has_a_place_at_any_width() {
    assert_eq!(text(80), ["m gamepad   M for all   q close"]);
    assert_eq!(text(31).len(), 1);
    assert_eq!(text(30), ["m gamepad   M for all", "q close"]);
    assert_eq!(text(1), ["m gamepad", "M for all", "q close"]);
}
