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

fn button(button: Buttons, target: Option<&str>) -> Change {
    Change::Button(button, target.map(str::to_string))
}

#[test]
fn changes_only_what_it_must() {
    let level = Change::Vibration(Percent::new(50).unwrap());
    assert_eq!(apply(level.clone(), None), FILE.replace("80", "50"));
    assert_eq!(level.apply("", None).unwrap(), "vibration = 50\n");
    // However the user spelled it.
    let jump = button(Buttons::GL, Some("LeftClick"));
    assert_eq!(apply(jump, None), FILE.replace("'A'", "\"LeftClick\""));
    let stick = button(Buttons::LEFT_STICK, Some("X"));
    assert_eq!(apply(stick, None), FILE.replace("'none'", "\"X\""));
    let usual = button(Buttons::GL, None);
    assert_eq!(apply(usual, None), FILE.replace("gl = 'A' # jump\n", ""));
}

#[test]
fn adds_what_is_missing() {
    let c = button(Buttons::C, Some("Home"));
    assert_eq!(c.apply("", None).unwrap(), "[buttons]\nC = \"Home\"\n");
    // The vibration must not end up inside of the table.
    let level = Change::Vibration(Percent::FULL);
    let config = Config::parse(&level.apply("[buttons]\nGL = 'A'\n", None).unwrap()).unwrap();
    assert_eq!(config.buttons.entries().len(), 1);
    let gyro = Change::Gyro("ZL".into()).apply("", Some("Hades")).unwrap();
    let speed = Change::GyroSpeed(1.4).apply(&gyro, Some("hades")).unwrap();
    assert!(speed.contains("[games.Hades.mouse]\ngyro = \"ZL\"\ngyro_speed = 1.4\n"));
}

#[test]
fn finds_a_game_by_any_spelling() {
    let mode = Change::Mode(Some(Mode::Xbox360));
    let text = apply(mode, Some("fallguys"));
    assert_eq!(text, format!("{FILE}mode = \"xbox\"\n"));
    let back = Change::Mode(None).apply(&text, Some("Fall Guys")).unwrap();
    assert_eq!(back, FILE);
    let forget = apply(Change::ForgetButtons, Some("Fall Guys"));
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
    assert!(button(Buttons::A, Some("Turbo")).apply("", None).is_err());
}

#[test]
fn works_with_the_template() {
    let template = include_str!("../../src/config/template.toml");
    let changes = [
        button(Buttons::GL, Some("LStick")),
        Change::Table(false),
        Change::Gyro("always".into()),
    ];
    let all = changes.iter().fold(template.to_string(), |text, change| {
        change.apply(&text, None).unwrap()
    });
    assert!(all.contains("[buttons]\nGL = \"LStick\"\n"), "{all}");
    let lines = |text: &str| text.lines().count();
    assert_eq!(lines(&all), lines(template) + 1);
}
