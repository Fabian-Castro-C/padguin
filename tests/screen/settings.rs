use super::*;
use crate::config::Key;
use crate::gamepad::Mode;
use crate::percent::Percent;
use crate::profile::Game;
use crate::protocol::buttons::Buttons;

const FILE: &str = "\
vibration = 80
[games.\"Fall Guys\"]
vibration = 30
";

struct Test {
    settings: Settings,
    status: Status,
    file: String,
}

impl Test {
    fn new() -> Self {
        let mut test = Self {
            settings: Settings::default(),
            status: Status::default(),
            file: FILE.to_string(),
        };
        test.refresh();
        test
    }

    fn refresh(&mut self) {
        let choices = Choices::parse(&self.file, self.settings.game());
        self.settings.refresh(choices.unwrap());
    }

    /// Presses a key and saves what it changes.
    fn press(&mut self, key: KeyCode) -> Outcome {
        let around = Around {
            status: &self.status,
            autostart: false,
        };
        let outcome = self.settings.press(key, around);
        if let Outcome::Act(Action::Change(game, change)) = &outcome {
            self.file = change.apply(&self.file, game.as_deref()).unwrap();
        }
        self.refresh();
        outcome
    }

    fn write(&mut self, text: &str) -> Outcome {
        self.press(KeyCode::Enter);
        for c in text.chars() {
            self.press(KeyCode::Char(c));
        }
        self.press(KeyCode::Enter)
    }

    fn choose(&mut self, item: Item) {
        self.settings.selected = item;
    }
}

fn ask(request: Request) -> Outcome {
    Outcome::Act(Action::Ask(request))
}

#[test]
fn arrows_go_through_the_games() {
    let mut test = Test::new();
    test.status.game = Some(Game {
        label: "Hades".into(),
        key: None,
    });
    let games = [Some("Fall Guys"), Some("Hades"), None];
    for game in games {
        assert_eq!(test.press(KeyCode::Right), Outcome::Stay);
        assert_eq!(test.settings.game(), game);
    }
    test.press(KeyCode::Left);
    assert_eq!(test.settings.game(), Some("Hades"));
    test.write("fallguys");
    assert_eq!(test.settings.game(), Some("Fall Guys"));
    test.write("Celeste");
    assert_eq!(test.settings.game(), Some("Celeste"));
    test.write("");
    assert_eq!(test.settings.game(), None);
}

#[test]
fn changes_only_the_chosen_game() {
    let mut test = Test::new();
    test.write("Fall Guys");
    test.choose(Item::Key(Key::Vibration));
    test.press(KeyCode::Right);
    assert_eq!(test.file, FILE.replace("30", "40"));
    test.press(KeyCode::Backspace);
    assert_eq!(test.file, FILE.replace("vibration = 30\n", ""));
    // Now there is nothing left to forget.
    assert_eq!(test.press(KeyCode::Backspace), Outcome::Stay);
}

#[test]
fn takes_what_the_user_writes() {
    let mut test = Test::new();
    let gl = Key::Button(Buttons::GL);
    test.choose(Item::Key(gl));
    test.write("l3+zl");
    assert_eq!(gl.value(&test.settings.choices).unwrap(), "LStick+ZL");
    let Outcome::Say(Message::Error(_)) = test.write("turbo") else {
        panic!("there is no such button");
    };
    // It waits for something better.
    assert_eq!(test.settings.typing.as_deref(), Some("turbo"));
    test.press(KeyCode::Esc);
    assert_eq!(test.settings.typing, None);
    test.write("");
    assert_eq!(gl.value(&test.settings.choices), None);
}

#[test]
fn asks_before_it_forgets_a_game() {
    let mut test = Test::new();
    assert_eq!(test.press(KeyCode::Delete), Outcome::Stay);
    test.press(KeyCode::Right);
    let Outcome::Say(Message::Question(text, action)) = test.press(KeyCode::Delete) else {
        panic!("it must ask");
    };
    assert!(text.contains("Fall Guys"));
    let game = Some("Fall Guys".to_string());
    assert_eq!(action, Action::Change(game, Change::ForgetGame));
}

#[test]
fn changes_what_is_not_in_the_file() {
    let mut test = Test::new();
    test.choose(Item::Mode);
    let next = Request::Mode(Mode::Ps5Haptics, None);
    assert_eq!(test.press(KeyCode::Right), ask(next));
    let before = Request::Mode(Mode::Switch2, None);
    assert_eq!(test.press(KeyCode::Left), ask(before));
    test.choose(Item::Grip);
    assert_eq!(test.press(KeyCode::Enter), ask(Request::Split(None)));
    test.status.grip = Grip::Separate;
    assert_eq!(test.press(KeyCode::Enter), ask(Request::Join(None)));
    test.choose(Item::Autostart);
    let autostart = Outcome::Act(Action::SetAutostart(true));
    assert_eq!(test.press(KeyCode::Right), autostart);
    test.choose(Item::File);
    assert_eq!(test.press(KeyCode::Enter), Outcome::Act(Action::EditFile));
}

#[test]
fn moves_through_the_whole_list() {
    let mut test = Test::new();
    test.press(KeyCode::Up);
    assert_eq!(test.settings.selected, Item::Scope);
    test.press(KeyCode::Down);
    assert_eq!(test.settings.selected, Item::Key(Key::Vibration));
    let level = Change::Vibration(Percent::new(90).unwrap());
    let change = Outcome::Act(Action::Change(None, level));
    assert_eq!(test.press(KeyCode::Right), change);
    for _ in 0..9 {
        test.press(KeyCode::PageDown);
    }
    let last = Key::TableButton(Buttons::ZL);
    assert_eq!(test.settings.selected, Item::Key(last));
    assert_eq!(test.press(KeyCode::Esc), Outcome::Leave);
}
