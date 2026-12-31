use super::*;
use sw2pad::gamepad::Mode;
use sw2pad::protocol::advertisement::Model;
use sw2pad::status::{Controller, Input};

#[test]
fn says_how_often_each_controller_answers() {
    let player = |all: &[Option<u16>]| status::Player {
        number: 1,
        mode: Mode::Ps5,
        joined: all.len() > 1,
        controllers: all.iter().map(|&hz| controller(hz)).collect(),
        input: Input::default(),
    };
    assert_eq!(pace(&player(&[Some(133)])), "133 Hz");
    assert_eq!(pace(&player(&[Some(131), Some(129)])), "131 / 129 Hz");
    // Nothing is better than a number that means nothing.
    assert_eq!(pace(&player(&[None])), "");
}

fn controller(hz: Option<u16>) -> Controller {
    Controller {
        model: Model::JoyConLeft,
        paired: true,
        power: None,
        hz,
    }
}
