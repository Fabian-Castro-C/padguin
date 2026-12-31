use super::*;

#[test]
fn every_picture_works() {
    for (name, _) in PICTURES {
        let small = draw(name, 90, 90).unwrap();
        assert_eq!(small.width().max(small.height()), 90, "{name}");
        // Something is in the middle, and nothing in the corner.
        let pixels = small.as_slice();
        let middle = small.height() / 2 * small.width() + small.width() / 2;
        assert!(pixels[middle as usize].a > 200, "{name}");
        assert_eq!(pixels[0].a, 0, "{name}");
    }
}

#[test]
fn draws_nothing_without_space() {
    assert!(draw("pro", 0, 10).is_none());
    assert!(draw("wii", 10, 10).is_none());
}
