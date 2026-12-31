use super::*;

#[test]
fn what_is_not_there_is_erased() {
    let regions = [(0x10, vec![1, 2]), (0x13, vec![3])];
    assert_eq!(read(&regions, 0xF, 6), [0xFF, 1, 2, 0xFF, 3, 0xFF]);
    assert_eq!(read(&regions, u32::MAX, 2), [0xFF; 2]);
}
