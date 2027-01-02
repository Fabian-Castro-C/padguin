use super::*;
use crate::config::Config;

fn choices(text: &str, game: Option<&str>) -> Choices {
    Choices::parse(text, game).unwrap()
}

/// Changes a file with nothing in it this many times.
fn stepped(key: Key, up: bool, times: usize) -> String {
    let mut text = String::new();
    for _ in 0..times {
        if let Some(change) = key.step(&choices(&text, None), up) {
            text = change.apply(&text, None).unwrap();
        }
    }
    key.value(&choices(&text, None)).unwrap_or_default()
}

#[test]
fn every_value_can_be_typed_again() {
    let text = "buttons.GL = 'l3'\nmouse.gyro = 'ZR'\nmouse.table_speed = 1.4";
    let choices = choices(text, None);
    for key in keys(false) {
        let Some(value) = key.value(&choices) else {
            assert!(matches!(key, Key::Button(_) | Key::TableButton(_)));
            continue;
        };
        let new = key.change(&value).unwrap().apply(text, None).unwrap();
        let again = Choices::parse(&new, None).unwrap();
        assert_eq!(key.value(&again), Some(value), "{key:?}");
    }
}

#[test]
fn steps_through_every_value() {
    assert_eq!(stepped(Key::Vibration, false, 3), "70");
    assert_eq!(stepped(Key::Vibration, false, 30), "0");
    assert_eq!(stepped(Key::Vibration, true, 1), "100");
    assert_eq!(stepped(Key::TableSpeed, true, 3), "1.3");
    assert_eq!(stepped(Key::GyroSpeed, false, 30), "0.1");
    assert_eq!(stepped(Key::Gyro, true, 1), "ZL");
    assert_eq!(stepped(Key::Gyro, false, 1), "always");
    assert_eq!(stepped(Key::Table, true, 1), "off");
    assert_eq!(stepped(Key::XboxLetters, true, 1), "on");
    assert_eq!(stepped(Key::CemuhookPort, true, 2), "26762");
    let gl = Key::Button(Buttons::GL);
    assert_eq!(stepped(gl, true, 1), "none");
    assert_eq!(stepped(gl, true, 2), "Y");
    assert_eq!(stepped(gl, false, 1), "ForwardClick");
    assert_eq!(stepped(gl, true, targets().len() + 1), "");
    let l = Key::TableButton(Buttons::L);
    assert_eq!(stepped(l, true, 1), "RightClick");
}

#[test]
fn games_start_from_what_is_usual() {
    let text = "vibration = 50\nbuttons.GL = 'A'\n[games.Hades]\nbuttons.GR = 'B'";
    let hades = choices(text, Some("Hades"));
    let value = |key: Key| key.value(&hades).unwrap_or_default();
    assert_eq!(value(Key::Button(Buttons::GL)), "A");
    assert_eq!(value(Key::Button(Buttons::GR)), "B");
    assert_eq!(value(Key::Mode), "");
    let first = Key::Mode.step(&hades, true).unwrap();
    assert_eq!(first, Change::Mode(Mode::Ps5));
    let more = Key::Vibration.step(&hades, true).unwrap();
    let new = more.apply(text, Some("Hades")).unwrap();
    let config = Config::parse(&new).unwrap();
    assert_eq!(config.vibration.get(), 50);
    assert!(keys(true).iter().all(|key| !key.is_shared()));
}
