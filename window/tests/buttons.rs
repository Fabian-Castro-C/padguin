use super::*;
use padguin::gamepad::Mode;
use padguin::status::{Controller, Input};

const LEFT: Model = Model::JoyConLeft;
const RIGHT: Model = Model::JoyConRight;

fn player(models: &[Model]) -> Player {
    let controller = |&model| Controller {
        model,
        paired: true,
        power: None,
        hz: None,
    };
    Player {
        number: 1,
        mode: Mode::Ps5,
        joined: models.len() > 1,
        controllers: models.iter().map(controller).collect(),
        input: Input::default(),
        output: Input::default(),
    }
}

#[test]
fn each_controller_has_its_own_buttons() {
    let (left, right) = (of(&player(&[LEFT])), of(&player(&[RIGHT])));
    assert!(left.contains(Buttons::UP) && !left.contains(Buttons::A));
    assert!(right.contains(Buttons::C) && !right.contains(Buttons::MINUS));
    assert_eq!(of(&player(&[LEFT, RIGHT])), left | right);
    let pro = of(&player(&[Model::ProController]));
    assert!(pro.contains(Buttons::GL | Buttons::GR | Buttons::C));
    assert_eq!(pro.without(RAILS), pro);
    for models in [
        &[LEFT][..],
        &[RIGHT],
        &[LEFT, RIGHT],
        &[Model::ProController],
    ] {
        let player = player(models);
        let first = from_number(first(&player)).unwrap();
        assert!(of(&player).contains(first));
    }
}

#[test]
fn a_joycon_on_its_own_is_sideways() {
    let left = player(&[LEFT]);
    assert_eq!(configured(&left, Buttons::LEFT), Buttons::B);
    let pair = player(&[LEFT, RIGHT]);
    assert_eq!(configured(&pair, Buttons::LEFT), Buttons::LEFT);
}

#[test]
fn finds_the_button_to_hold() {
    let held = |models: &[Model]| behind(&player(models), Buttons::ZL);
    assert_eq!(held(&[Model::ProController]), Buttons::ZL);
    assert_eq!(held(&[LEFT, RIGHT]), Buttons::ZL);
    // Held sideways, the trigger on the left is another button.
    assert_eq!(held(&[LEFT]), Buttons::L);
    assert_eq!(held(&[RIGHT]), Buttons::R);
    assert_eq!(behind(&player(&[LEFT]), Buttons::GL), Buttons::GL);
}

#[test]
fn numbers_that_are_no_button() {
    assert_eq!(from_number(-1), None);
    assert_eq!(from_number(COUNT as i32), None);
    assert_eq!(from_number(25), Some(Buttons::GL));
}

#[test]
fn labels_are_short() {
    assert_eq!(label("LStick"), "L3");
    assert_eq!(label("L+LeftClick"), "L + Left click");
    assert_eq!(label("none"), "Nothing");
}

#[test]
fn a_pair_has_two_of_some_buttons() {
    let pair = player(&[LEFT, RIGHT]);
    let own = (0..COUNT).map(|i| Buttons(1 << i));
    let own = own.filter(|b| of(&pair).contains(*b));
    let mut labels: Vec<_> = own.map(|b| full_label(&pair, b)).collect();
    assert!(labels.contains(&"Left SL".to_string()) && labels.contains(&"Left".to_string()));
    let count = labels.len();
    labels.sort();
    labels.dedup();
    assert_eq!(labels.len(), count);
    let rail = from_number(21).unwrap();
    assert_eq!(full_label(&player(&[LEFT]), rail), "SL");
}
