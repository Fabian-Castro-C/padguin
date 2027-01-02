use super::*;
use padguin::protocol::advertisement::Model;
use padguin::status::{Controller, Input};

fn player(model: Model) -> Player {
    Player {
        number: 1,
        mode: Mode::Ps5,
        joined: false,
        controllers: vec![Controller {
            model,
            paired: true,
            power: None,
            hz: None,
        }],
        input: Input::default(),
        output: Input::default(),
    }
}

fn name(button: Buttons, mode: Mode, settings: &str) -> String {
    let choices = Choices::parse(settings, None).unwrap();
    of(&player(Model::ProController), button, mode, &choices, false).name
}

#[test]
fn follows_every_setting() {
    assert_eq!(name(Buttons::B, Mode::XboxOne, ""), "A");
    let letters = "xbox_letters = true";
    assert_eq!(name(Buttons::B, Mode::XboxOne, letters), "B");
    assert_eq!(name(Buttons::GL, Mode::Ps5, ""), "");
    let both = "buttons.GL = 'A+LeftClick'";
    assert_eq!(name(Buttons::GL, Mode::Ps5, both), "Circle + Left click");
    assert_eq!(name(Buttons::A, Mode::Ps5, "buttons.A = 'none'"), "");
}

#[test]
fn knows_how_a_joycon_is_held() {
    let left = player(Model::JoyConLeft);
    let choices = Choices::default();
    let sideways = of(&left, Buttons::LEFT, Mode::Ps5, &choices, false);
    assert_eq!(
        (sideways.places, sideways.name.as_str()),
        (Buttons::B, "Cross")
    );
    // One that only the other controller has.
    let none = of(&left, Buttons::A, Mode::Ps5, &choices, false);
    assert_eq!(none, Outcome::default());
    // On a table it clicks.
    let click = of(&left, Buttons::L, Mode::Ps5, &choices, true);
    assert_eq!(click.places, Buttons::default());
    assert!(click.name.ends_with("click"), "{}", click.name);
}
