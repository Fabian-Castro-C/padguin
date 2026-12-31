use super::*;
use crate::protocol::buttons::Buttons;

const SAMPLE: &str = r#"
vibration = 80

[buttons]
GL = "L3"
GR = "R3"

[games.fallguys]
mode = "xbox"
buttons.GL = "A"
mouse.table = false

[games."Dolphin Emu"]
vibration = 30
"#;

fn steam(folder: &str) -> Program {
    let path = format!("/x/steamapps/common/{folder}/game");
    Program::from_command(&["reaper", "SteamLaunch", "AppId=7", "--", &path]).unwrap()
}

fn program(path: &str) -> Program {
    Program::from_command(&[path]).unwrap()
}

#[test]
fn a_game_changes_only_what_it_says() {
    let config = Config::parse(SAMPLE).unwrap();
    let usual = config.profile(&[program("/usr/bin/bash")]);
    assert_eq!((usual.vibration.get(), usual.mode), (80, None));
    assert_eq!(usual.game, None);
    assert!(usual.mouse.table);
    assert_eq!(usual.buttons.apply(Buttons::GL), Buttons::LEFT_STICK);

    let game = config.profile(&[program("/usr/bin/bash"), steam("Fall Guys")]);
    assert_eq!((game.vibration.get(), game.mode), (80, Some(Mode::Xbox360)));
    assert_eq!(game.buttons.apply(Buttons::GL), Buttons::A);
    assert_eq!(game.buttons.apply(Buttons::GR), Buttons::RIGHT_STICK);
    assert!(!game.mouse.table);
    let expected = Game {
        label: "Fall Guys".into(),
        key: Some("fallguys".into()),
    };
    assert_eq!(game.game, Some(expected));
}

#[test]
fn games_outside_of_steam_need_their_own_rules() {
    let config = Config::parse(SAMPLE).unwrap();
    let emulator = config.profile(&[program("/usr/bin/dolphin-emu")]);
    assert_eq!(emulator.vibration.get(), 30);
    assert_eq!(emulator.game.unwrap().label, "dolphin-emu");
}

#[test]
fn names_a_steam_game_without_rules() {
    let config = Config::parse(SAMPLE).unwrap();
    let game = config.profile(&[steam("Hades")]);
    assert_eq!(game.vibration.get(), 80);
    let expected = Game {
        label: "Hades".into(),
        key: None,
    };
    assert_eq!(game.game, Some(expected));
    // One with rules matters more.
    let both = config.profile(&[steam("Hades"), steam("Fall Guys")]);
    assert_eq!(both.game.unwrap().label, "Fall Guys");
}

#[test]
fn says_where_the_mistake_is() {
    for (text, line, clue) in [
        ("vibration = 101", 1, "from 0 to 100"),
        ("\nvibration = -1", 2, "from 0 to 100"),
        ("vibration = 'x'", 1, "string"),
        ("vibracion = 3", 1, "vibracion"),
        ("[buttons]\nGL = 'L4'", 2, "`L4`"),
        ("[buttons]\nA = 'B'\nQ = 'A'", 3, "`Q`"),
        (
            "[games.x]\nmode = 'wii'",
            2,
            "ps5, ps5haptics, ps4, xbox, xboxone, switch, switch2",
        ),
        ("[games.x]\n\nmood = 'ps5'", 3, "mood"),
        ("[cemuhook]\nport = 80", 2, "from 1024 to 65535"),
        ("vibration = ", 1, ""),
    ] {
        let error = Config::parse(text).unwrap_err();
        let start = format!("config.toml, line {line}: ");
        assert!(error.starts_with(&start), "{text:?}: {error}");
        assert!(error.contains(clue), "{text:?}: {error}");
        assert!(!error.contains('\n'), "{text:?}: {error}");
    }
}

#[test]
fn the_port_for_emulators_is_the_same_in_every_game() {
    let text = format!(
        "[cemuhook]\nenabled = false\nport = 26761\n{}",
        &SAMPLE[SAMPLE.find("[games").unwrap()..]
    );
    let config = Config::parse(&text).unwrap();
    for running in [vec![], vec![steam("Fall Guys")]] {
        let cemuhook = config.profile(&running).cemuhook;
        assert_eq!((cemuhook.enabled, cemuhook.port.get()), (false, 26761));
    }
    assert!(Config::default().profile(&[]).cemuhook.enabled);
}
