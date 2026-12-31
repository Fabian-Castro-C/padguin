use super::*;

#[test]
fn only_gamepads_have_a_name() {
    for model in [Model::DualSense, Model::Switch2] {
        assert_eq!(Model::parse(model.name()), Some(model));
    }
    assert_eq!(Model::parse("keyboard"), None);
    assert_eq!(Model::parse(""), None);
}

/// The kinds of interface that Linux gives to a keyboard, a disk or a network card
/// are not here, except HID, whose reports say what it is.
#[test]
fn no_model_is_anything_else() {
    const SOUND: u8 = 1;
    const HID: u8 = 3;
    const VENDOR: u8 = 0xFF;
    for model in [Model::DualSense, Model::Switch2] {
        let Descriptors {
            configuration,
            report,
            ..
        } = model.descriptors();
        let mut rest = &configuration[..];
        while let [size, kind, ..] = *rest {
            if kind == 4 {
                assert!([SOUND, HID, VENDOR].contains(&rest[5]), "{model:?}");
            }
            rest = &rest[usize::from(size)..];
        }
        // Its only collection for programs is a gamepad.
        assert_eq!(report[..6], [0x05, 0x01, 0x09, 0x05, 0xA1, 0x01]);
    }
}
