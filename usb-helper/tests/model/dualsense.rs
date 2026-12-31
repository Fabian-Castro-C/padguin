use super::*;

#[test]
fn descriptors_add_up() {
    let Descriptors { configuration, .. } = descriptors();
    let total = u16::from_le_bytes([configuration[2], configuration[3]]);
    assert_eq!(usize::from(total), configuration.len());
    let mut rest = &configuration[..];
    let mut interfaces = 0;
    while let [size, kind, ..] = *rest {
        // Each interface counts once, not once for each of its settings.
        interfaces += u8::from(kind == 4 && rest[3] == 0);
        rest = &rest[usize::from(size)..];
    }
    assert_eq!(interfaces, configuration[4]);
    let sound: usize = SOUND_CONTROL[9..].len();
    assert_eq!(usize::from(SOUND_CONTROL[14]), sound);
}
