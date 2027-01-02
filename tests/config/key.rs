use super::*;
use crate::config::keys;

#[test]
fn every_name_leads_back_to_its_setting() {
    for key in keys(true).into_iter().chain(keys(false)) {
        assert_eq!(Key::parse(&key.name()), Some(key), "{key:?}");
    }
    assert_eq!(Key::Button(Buttons::GL).name(), "buttons.GL");
    assert_eq!(Key::TableButton(Buttons::L).name(), "mouse.buttons.L");
    let stick = Key::Button(Buttons::LEFT_STICK);
    assert_eq!(Key::parse("buttons.l3"), Some(stick));
    for bad in [
        "",
        "mouse",
        "buttons.",
        "buttons.Turbo",
        "mouse.table.L",
        "L",
    ] {
        assert_eq!(Key::parse(bad), None, "{bad}");
    }
}

#[test]
fn takes_what_people_type() {
    let gl = Key::Button(Buttons::GL);
    let change = gl.change("l3 + zl").unwrap();
    assert_eq!(change, Change::Button(Buttons::GL, "LStick+ZL".into()));
    assert_eq!(Key::Table.change("off"), Ok(Change::Table(false)));
    assert_eq!(Key::Cemuhook.change("true"), Ok(Change::Cemuhook(true)));
    let letters = Key::XboxLetters.change("on");
    assert_eq!(letters, Ok(Change::XboxLetters(true)));
    assert_eq!(Key::GyroSpeed.change("1.5"), Ok(Change::GyroSpeed(1.5)));
    let hold = Change::Gyro(Gyro::While(Buttons::ZR));
    assert_eq!(Key::Gyro.change("zr"), Ok(hold));
}

#[test]
fn says_what_is_wrong() {
    for (key, text, help) in [
        (Key::Vibration, "101", "0 to 100"),
        (Key::Mode, "wii", "ps5"),
        (Key::Table, "maybe", "on or off"),
        (Key::TableSpeed, "fast", "0.1 to 10"),
        (Key::Gyro, "Turbo", "always"),
        (Key::CemuhookPort, "80", "1024"),
        (Key::Button(Buttons::A), "Turbo", "no button"),
        (Key::Buttons, "A", "buttons.L"),
    ] {
        let problem = key.change(text).unwrap_err();
        assert!(problem.contains(help), "{problem}");
    }
}
