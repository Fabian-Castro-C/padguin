use super::*;

const FILE: &str = "\
vibration = 80
mouse.gyro = 'ZL'
buttons.GL = 'L3'
cemuhook.enabled = false
[games.'Fall Guys']
mode = 'xbox'
xbox_letters = true
mouse.table = false
buttons.GR = 'none'
[games.Hades]
vibration = 30
";

fn parse(game: Option<&str>) -> Choices {
    Choices::parse(FILE, game).unwrap()
}

#[test]
fn reads_what_is_for_every_game() {
    let all = parse(None);
    assert_eq!(all.games, ["Fall Guys", "Hades"]);
    assert_eq!((all.mode, all.vibration.get()), (None, 80));
    assert_eq!(all.buttons, [(Buttons::GL, "LStick".to_string())]);
    assert!(all.mouse.table);
    assert!(!all.cemuhook.enabled);
    assert!(!all.xbox_letters);
}

#[test]
fn a_game_changes_only_what_it_says() {
    let fall_guys = parse(Some("fallguys"));
    assert_eq!(fall_guys.mode, Some(Mode::Xbox360));
    assert_eq!(fall_guys.vibration.get(), 80);
    assert_eq!(fall_guys.buttons, [(Buttons::GR, "none".to_string())]);
    assert!(!fall_guys.mouse.table);
    assert!(!fall_guys.cemuhook.enabled);
    assert!(fall_guys.xbox_letters);
    // Both the usual changes and its own.
    let both = fall_guys.remap.entries();
    let both: Vec<_> = both.iter().map(|(_, to)| to.as_str()).collect();
    assert_eq!(both, ["none", "LStick"]);
    assert_eq!(fall_guys.mouse.gyro, mouse::Gyro::While(Buttons::ZL));
    assert_eq!(parse(Some("Hades")).vibration.get(), 30);
    // One that is not there yet behaves as usual.
    let unknown = parse(Some("Celeste"));
    assert_eq!((unknown.vibration.get(), unknown.buttons.len()), (80, 0));
}

#[test]
fn knows_what_the_user_wrote() {
    let button = |button| Key::Button(button);
    let all = [
        Key::Vibration,
        Key::Gyro,
        button(Buttons::GL),
        Key::Cemuhook,
    ];
    assert_eq!(parse(None).own, all);
    let fall_guys = parse(Some("fallguys"));
    let own = [Key::Mode, Key::XboxLetters, Key::Table, button(Buttons::GR)];
    assert_eq!(fall_guys.own, own);
    assert!(!fall_guys.is_own(Key::Vibration));
    assert!(parse(Some("Celeste")).own.is_empty());
    // By any name.
    let other = Choices::parse("buttons = { l3 = 'A' }", None).unwrap();
    assert_eq!(other.own, [button(Buttons::LEFT_STICK)]);
}
