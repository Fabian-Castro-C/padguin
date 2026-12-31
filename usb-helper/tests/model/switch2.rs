use super::*;

#[test]
fn descriptors_add_up() {
    let Descriptors { configuration, .. } = descriptors();
    let total = u16::from_le_bytes([configuration[2], configuration[3]]);
    assert_eq!(usize::from(total), configuration.len());
    assert_eq!(DESCRIPTOR.len(), 97);
}
