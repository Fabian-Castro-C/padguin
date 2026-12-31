use super::*;
use crate::mouse::Clicks;
use crate::protocol::buttons::Buttons;
use crate::protocol::motion::Motion;

const RAIL_DOWN: [f32; 3] = [1.0, 0.0, 0.0];
const FLAT: [f32; 3] = [0.0, 1.0, 0.0];

struct Desk {
    table: Table,
    settings: Settings,
    clock: u32,
}

impl Desk {
    fn new() -> Self {
        Self {
            table: Table::default(),
            settings: Settings::default(),
            clock: 0,
        }
    }

    /// Lets 8 ms pass for a right Joy-Con.
    fn see(&mut self, accel: [f32; 3], slide: Option<(u16, u16)>) -> Option<Pointing> {
        let mut state = State::default();
        self.feel(accel, slide, &mut state)
    }

    fn feel(
        &mut self,
        accel: [f32; 3],
        slide: Option<(u16, u16)>,
        state: &mut State,
    ) -> Option<Pointing> {
        self.clock += 8;
        state.slide = slide;
        state.motion = Motion {
            accel,
            clock: self.clock,
            ..Motion::default()
        };
        self.table.take(Model::JoyConRight, state, &self.settings)
    }

    fn standing() -> Self {
        let mut desk = Self::new();
        for _ in 0..50 {
            desk.see(RAIL_DOWN, Some((100, 100)));
        }
        desk
    }
}

#[test]
fn slides_in_every_direction() {
    let mut desk = Desk::standing();
    let moved = desk.see(RAIL_DOWN, Some((110, 80))).unwrap();
    assert_eq!((moved.x, moved.y), (10.0 * STEP, -20.0 * STEP));
    // It wraps around.
    let mut desk = Desk::standing();
    desk.see(RAIL_DOWN, Some((65530, 0)));
    let moved = desk.see(RAIL_DOWN, Some((4, 65535))).unwrap();
    assert_eq!((moved.x, moved.y), (10.0 * STEP, -STEP));
}

#[test]
fn is_not_a_mouse_in_a_hand_or_a_grip() {
    let mut desk = Desk::new();
    for x in 0..100 {
        assert_eq!(desk.see(FLAT, Some((x, 0))), None);
    }
    // Standing on the opposite side, with a finger on the sensor.
    for x in 0..100 {
        assert_eq!(desk.see([-1.0, 0.0, 0.0], Some((x, 0))), None);
    }
}

#[test]
fn does_not_jump_after_lifting_it() {
    let mut desk = Desk::standing();
    let lifted = desk.see(RAIL_DOWN, None).unwrap();
    assert_eq!((lifted.x, lifted.y), (0.0, 0.0));
    let back = desk.see(RAIL_DOWN, Some((900, 900))).unwrap();
    assert_eq!((back.x, back.y), (0.0, 0.0));
}

#[test]
fn a_knock_does_not_drop_what_it_drags() {
    let mut desk = Desk::standing();
    assert!(desk.see([-3.0, 1.0, 0.0], Some((100, 100))).is_some());
    for _ in 0..100 {
        desk.see(FLAT, None);
    }
    assert_eq!(desk.see(FLAT, None), None);
}

#[test]
fn its_buttons_and_stick_leave_the_gamepad() {
    let mut desk = Desk::standing();
    let mut state = State {
        buttons: Buttons::R | Buttons::ZR | Buttons::A,
        right_stick: Stick { x: 0.2, y: 1.0 },
        ..State::default()
    };
    let pointing = desk.feel(RAIL_DOWN, None, &mut state).unwrap();
    assert_eq!(pointing.clicks, Clicks::LEFT | Clicks::RIGHT);
    assert!((pointing.scroll - SCROLL * 0.008).abs() < 1e-4);
    assert_eq!(state.buttons, Buttons::A);
    assert_eq!(state.right_stick, Stick::default());
}

#[test]
fn can_be_off() {
    let mut desk = Desk::standing();
    desk.settings.table = false;
    let mut state = State {
        buttons: Buttons::R,
        ..State::default()
    };
    assert_eq!(desk.feel(RAIL_DOWN, Some((0, 0)), &mut state), None);
    assert_eq!(state.buttons, Buttons::R);
}

#[test]
fn the_left_one_stands_on_its_other_side() {
    let state = State {
        motion: Motion {
            accel: [-1.0, 0.0, 0.0],
            ..Motion::default()
        },
        ..State::default()
    };
    assert_eq!(weight_on_rail(Model::JoyConLeft, &state), Some(1.0));
    assert_eq!(weight_on_rail(Model::ProController, &state), None);
}
