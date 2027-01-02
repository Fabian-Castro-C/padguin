use super::*;

const FILE: &str = "\
# Mine
vibration = 80  # not too strong

[buttons]
gl = 'A' # jump
L3 = 'none'

[games.\"Fall Guys\"]
buttons.GR = 'B'
";

fn apply(change: Change, game: Option<&str>) -> String {
    change.apply(FILE, game).unwrap()
}

fn button(button: Buttons, target: &str) -> Change {
    Change::Button(button, target.to_string())
}

#[test]
fn changes_only_what_it_must() {
    let level = Change::Vibration(Percent::new(50).unwrap());
    assert_eq!(apply(level.clone(), None), FILE.replace("80", "50"));
    assert_eq!(level.apply("", None).unwrap(), "vibration = 50\n");
    // However the user spelled it.
    let jump = button(Buttons::GL, "LeftClick");
    assert_eq!(apply(jump, None), FILE.replace("'A'", "\"LeftClick\""));
    let stick = button(Buttons::LEFT_STICK, "X");
    assert_eq!(apply(stick, None), FILE.replace("'none'", "\"X\""));
    let usual = Change::Forget(Key::Button(Buttons::GL));
    assert_eq!(apply(usual, None), FILE.replace("gl = 'A' # jump\n", ""));
}

#[test]
fn adds_what_is_missing() {
    let c = button(Buttons::C, "Home");
    assert_eq!(c.apply("", None).unwrap(), "[buttons]\nC = \"Home\"\n");
    // The vibration must not end up inside of the table.
    let level = Change::Vibration(Percent::FULL);
    let config = Config::parse(&level.apply("[buttons]\nGL = 'A'\n", None).unwrap()).unwrap();
    assert_eq!(config.buttons.entries().len(), 1);
    let gyro = Change::Gyro(Gyro::While(Buttons::ZL))
        .apply("", Some("Hades"))
        .unwrap();
    let speed = Change::GyroSpeed(1.4).apply(&gyro, Some("hades")).unwrap();
    assert!(speed.contains("[games.Hades.mouse]\ngyro = \"ZL\"\ngyro_speed = 1.4\n"));
}

#[test]
fn finds_a_game_by_any_spelling() {
    let mode = Change::Mode(Mode::Xbox360);
    let text = apply(mode, Some("fallguys"));
    assert_eq!(text, format!("{FILE}mode = \"xbox\"\n"));
    let back = Change::Forget(Key::Mode)
        .apply(&text, Some("Fall Guys"))
        .unwrap();
    assert_eq!(back, FILE);
    let forget = apply(Change::Forget(Key::Buttons), Some("Fall Guys"));
    let config = Config::parse(&forget).unwrap();
    assert!(config.games["Fall Guys"].buttons.entries().is_empty());
    assert_eq!(config.buttons.entries().len(), 2);
    let new = apply(Change::Table(false), Some("Hades II"));
    assert_eq!(Config::parse(&new).unwrap().games.len(), 2);
}

#[test]
fn emulators_are_never_for_one_game() {
    let port = "26761".parse().unwrap();
    for game in [None, Some("Fall Guys")] {
        let off = apply(Change::Cemuhook(false), game);
        let both = Change::CemuhookPort(port).apply(&off, game).unwrap();
        let config = Config::parse(&both).unwrap();
        assert!(!config.cemuhook.enabled);
        assert_eq!(config.cemuhook.port, port);
        assert!(both.starts_with(FILE), "{both}");
    }
}

#[test]
fn never_writes_a_file_that_does_not_work() {
    assert!(
        Change::Table(true)
            .apply("vibration = ", Some("a"))
            .is_err()
    );
    assert!(Change::Table(true).apply("games = 1", Some("a")).is_err());
    assert!(Change::TableSpeed(99.0).apply("", None).is_err());
    assert!(button(Buttons::A, "Turbo").apply("", None).is_err());
}

#[test]
fn works_with_the_template() {
    let template = include_str!("../../src/config/template.toml");
    let changes = [
        button(Buttons::GL, "LStick"),
        Change::XboxLetters(true),
        Change::Table(false),
        Change::Gyro(Gyro::Always),
    ];
    let all = changes.iter().fold(template.to_string(), |text, change| {
        change.apply(&text, None).unwrap()
    });
    assert!(all.contains("[buttons]\nGL = \"LStick\"\n"), "{all}");
    let lines = |text: &str| text.lines().count();
    assert_eq!(lines(&all), lines(template) + 1);
}

#[test]
fn changes_what_buttons_do_on_a_table() {
    let click = Change::TableButton(Buttons::A, "BackClick".into());
    let text = click.apply(FILE, None).unwrap();
    assert!(
        text.contains("[mouse.buttons]\nA = \"BackClick\"\n"),
        "{text}"
    );
    // Nothing is left behind, but the user may want the header.
    let forget = Change::Forget(Key::TableButton(Buttons::A));
    let back = forget.apply(&text, None).unwrap();
    assert_eq!(back, text.replace("A = \"BackClick\"\n", ""));
    let all = Change::Forget(Key::TableButtons);
    assert_eq!(all.apply(&text, None).unwrap(), back);
}

#[test]
fn forgets_without_leaving_traces() {
    // What is not there needs no table.
    for key in [Key::Gyro, Key::Vibration, Key::TableButton(Buttons::L)] {
        assert_eq!(apply(Change::Forget(key), Some("Hades")), FILE);
    }
    assert_eq!(Change::Forget(Key::Gyro).apply("", None).unwrap(), "");
    let vibration = Change::Vibration(Percent::FULL);
    let text = apply(vibration, Some("Fall Guys"));
    let back = Change::Forget(Key::Vibration);
    assert_eq!(back.apply(&text, Some("fallguys")).unwrap(), FILE);
}

#[test]
fn forgets_a_whole_game() {
    let text = apply(Change::ForgetGame, Some("fall guys"));
    let config = Config::parse(&text).unwrap();
    assert!(config.games.is_empty());
    assert_eq!(config.buttons.entries().len(), 2);
    assert_eq!(apply(Change::ForgetGame, Some("Hades")), FILE);
    assert!(Change::ForgetGame.apply(FILE, None).is_err());
}
