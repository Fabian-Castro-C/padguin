use super::*;

fn shrink(rows: &[&[u8]], to: (u32, u32)) -> Vec<u8> {
    let from = ((rows[0].len() / CHANNELS) as u32, rows.len() as u32);
    let mut shrinker = Shrinker::new(from, to);
    rows.iter().for_each(|row| shrinker.push(row));
    shrinker.finish()
}

#[test]
fn averages_what_becomes_one() {
    let (white, black) = ([255; 4], [0, 0, 0, 255]);
    let row = [white, black, white, black].concat();
    let gray = [128, 128, 128, 255];
    assert_eq!(shrink(&[&row, &row], (2, 1)), [gray, gray].concat());
    // What cannot be seen has no color.
    let faint = [[255, 0, 0, 0], [0, 0, 255, 255]].concat();
    assert_eq!(shrink(&[&faint], (1, 1)), [0, 0, 128, 128]);
}

#[test]
fn keeps_the_brightness_in_any_size() {
    let row = [200, 100, 50, 255].repeat(37);
    let rows = vec![&row[..]; 23];
    for to in [(37, 23), (36, 22), (20, 13), (7, 23), (1, 1)] {
        let small = shrink(&rows, to);
        assert_eq!(small.len(), (to.0 * to.1) as usize * CHANNELS);
        let is_same = |p: &[u8]| p.iter().zip(&row).all(|(a, b)| a.abs_diff(*b) <= 1);
        assert!(small.chunks(CHANNELS).all(is_same), "{to:?}");
    }
}

#[test]
fn fits_without_growing() {
    assert_eq!(fit((1000, 740), (500, 500)), (500, 370));
    assert_eq!(fit((1000, 740), (5000, 74)), (100, 74));
    assert_eq!(fit((100, 50), (900, 900)), (100, 50));
    assert_eq!(fit((1000, 2), (10, 10)), (10, 1));
}
