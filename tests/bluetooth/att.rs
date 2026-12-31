use super::*;

#[test]
fn parses_a_characteristic_page() {
    let mut rsp = vec![READ_BY_TYPE_RSP, 21, 0x09, 0x00, 0x10, 0x0A, 0x00];
    rsp.extend([7; 16]);
    let page = parse_characteristics(&rsp);
    assert_eq!(page.len(), 1);
    assert_eq!((page[0].declaration, page[0].value), (9, 10));
    assert_eq!(find(&page, &[7; 16]).unwrap(), 10);
    assert!(find(&page, &[8; 16]).is_err());
}

#[test]
fn ignores_malformed_pages() {
    assert!(parse_characteristics(&[READ_BY_TYPE_RSP]).is_empty());
    assert!(parse_characteristics(&[READ_BY_TYPE_RSP, 0, 1, 2]).is_empty());
}
