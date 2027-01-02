//! Xbox gamepads, laid out exactly like the kernel's `xpad` driver does.

use std::io;

use evdev::{
    AbsInfo, AbsoluteAxisCode, AttributeSet, BusType, EventType, FFEffectCode, InputEvent, InputId,
    KeyCode, UinputAbsSetup,
};

use super::Gamepad;
use super::feedback::Feedback;
use crate::controller::State;
use crate::protocol::buttons::Buttons;
use crate::protocol::vibration::Rumble;
use crate::uinput;

/// Buttons go by position, as in Switch2Connect: the bottom one is A on an Xbox
/// gamepad and B on a Nintendo one. See [`by_letter`] for the other way.
const KEYS: [(KeyCode, Buttons); 11] = [
    (KeyCode::BTN_SOUTH, Buttons::B),
    (KeyCode::BTN_EAST, Buttons::A),
    // `xpad` reports X as BTN_NORTH and Y as BTN_WEST, whatever their names say.
    (KeyCode::BTN_NORTH, Buttons::Y),
    (KeyCode::BTN_WEST, Buttons::X),
    (KeyCode::BTN_TL, Buttons::L),
    (KeyCode::BTN_TR, Buttons::R),
    (KeyCode::BTN_SELECT, Buttons::MINUS),
    (KeyCode::BTN_START, Buttons::PLUS),
    (KeyCode::BTN_MODE, Buttons::HOME),
    (KeyCode::BTN_THUMBL, Buttons::LEFT_STICK),
    (KeyCode::BTN_THUMBR, Buttons::RIGHT_STICK),
];

const STICKS: [AbsoluteAxisCode; 4] = [
    AbsoluteAxisCode::ABS_X,
    AbsoluteAxisCode::ABS_Y,
    AbsoluteAxisCode::ABS_RX,
    AbsoluteAxisCode::ABS_RY,
];
const TRIGGERS: [AbsoluteAxisCode; 2] = [AbsoluteAxisCode::ABS_Z, AbsoluteAxisCode::ABS_RZ];
const DPAD: [AbsoluteAxisCode; 2] = [AbsoluteAxisCode::ABS_HAT0X, AbsoluteAxisCode::ABS_HAT0Y];

/// Everything the kernel offers for a gamepad with two motors.
const EFFECTS: [FFEffectCode; 6] = [
    FFEffectCode::FF_RUMBLE,
    FFEffectCode::FF_PERIODIC,
    FFEffectCode::FF_SQUARE,
    FFEffectCode::FF_TRIANGLE,
    FFEffectCode::FF_SINE,
    FFEffectCode::FF_GAIN,
];
const MAX_EFFECTS: u32 = 16;

const EVENTS: usize = KEYS.len() + STICKS.len() + TRIGGERS.len() + DPAD.len();

/// Kind, code and value of an input event.
type Event = (EventType, u16, i32);

/// What sets one Xbox gamepad apart from another.
pub struct Kind {
    name: &'static str,
    product: u16,
    version: u16,
    trigger_max: i32,
}

pub const XBOX_360: Kind = Kind {
    name: "Microsoft X-Box 360 pad",
    product: 0x028E,
    version: 0x0110,
    trigger_max: 255,
};
pub const XBOX_ONE: Kind = Kind {
    name: "Microsoft X-Box One S pad",
    product: 0x02EA,
    version: 0x0408,
    trigger_max: 1023,
};

pub struct XboxPad {
    feedback: Feedback,
    trigger_max: i32,
    letters: bool,
    last: [Event; EVENTS],
}

impl XboxPad {
    /// Calls `on_rumble` whenever a game changes the vibration.
    pub fn new(kind: &Kind, on_rumble: impl Fn(Rumble) + Send + 'static) -> io::Result<Self> {
        let trigger_max = kind.trigger_max;
        let keys: AttributeSet<KeyCode> = KEYS.iter().map(|&(key, _)| key).collect();
        let mut builder = uinput::builder()?
            .name(kind.name)
            .input_id(InputId::new(
                BusType::BUS_USB,
                0x045E,
                kind.product,
                kind.version,
            ))
            .with_keys(&keys)?
            .with_ff(&EFFECTS.iter().copied().collect::<AttributeSet<_>>())?
            .with_ff_effects_max(MAX_EFFECTS);
        let stick = AbsInfo::new(0, i16::MIN.into(), i16::MAX.into(), 16, 128, 0);
        let trigger = AbsInfo::new(0, 0, trigger_max, 0, 0, 0);
        let dpad = AbsInfo::new(0, -1, 1, 0, 0, 0);
        for (axes, info) in [(&STICKS[..], stick), (&TRIGGERS, trigger), (&DPAD, dpad)] {
            for &axis in axes {
                builder = builder.with_absolute_axis(&UinputAbsSetup::new(axis, info))?;
            }
        }
        Ok(Self {
            feedback: Feedback::new(builder.build()?, on_rumble)?,
            trigger_max,
            letters: false,
            last: translate(&State::default(), trigger_max),
        })
    }
}

impl Gamepad for XboxPad {
    /// Sends what changed since the last update, as a single event packet.
    fn update(&mut self, state: &State) -> io::Result<()> {
        let state = State {
            buttons: if self.letters {
                by_letter(state.buttons)
            } else {
                state.buttons
            },
            ..*state
        };
        let events = translate(&state, self.trigger_max);
        let changed: Vec<InputEvent> = events
            .iter()
            .zip(&self.last)
            .filter(|(new, old)| new != old)
            .map(|(&(kind, code, value), _)| InputEvent::new(kind.0, code, value))
            .collect();
        if !changed.is_empty() {
            self.feedback.device().emit(&changed)?;
            self.last = events;
        }
        Ok(())
    }

    fn match_letters(&mut self, on: bool) {
        self.letters = on;
    }
}

/// Trades places between A and B, and between X and Y, so that each one ends up where
/// an Xbox gamepad has the same letter.
pub fn by_letter(held: Buttons) -> Buttons {
    let pairs = [
        (Buttons::A, Buttons::B),
        (Buttons::B, Buttons::A),
        (Buttons::X, Buttons::Y),
        (Buttons::Y, Buttons::X),
    ];
    let rest = pairs.iter().fold(held, |rest, (own, _)| rest.without(*own));
    let moved = pairs.iter().filter(|(own, _)| held.contains(*own));
    moved.fold(rest, |all, (_, place)| all | *place)
}

fn translate(state: &State, trigger_max: i32) -> [Event; EVENTS] {
    let held = |button| i32::from(state.buttons.contains(button));
    let axes = [
        // Linux counts down as positive.
        stick(state.left_stick.x),
        stick(-state.left_stick.y),
        stick(state.right_stick.x),
        stick(-state.right_stick.y),
        held(Buttons::ZL) * trigger_max,
        held(Buttons::ZR) * trigger_max,
        held(Buttons::RIGHT) - held(Buttons::LEFT),
        held(Buttons::DOWN) - held(Buttons::UP),
    ];
    let codes = STICKS.into_iter().chain(TRIGGERS).chain(DPAD);

    let mut events = [(EventType::KEY, 0, 0); EVENTS];
    let (key_events, axis_events) = events.split_at_mut(KEYS.len());
    for (event, (key, button)) in key_events.iter_mut().zip(KEYS) {
        *event = (EventType::KEY, key.0, held(button));
    }
    for ((event, code), value) in axis_events.iter_mut().zip(codes).zip(axes) {
        *event = (EventType::ABSOLUTE, code.0, value);
    }
    events
}

fn stick(value: f32) -> i32 {
    (value * f32::from(i16::MAX)).round() as i32
}

#[cfg(test)]
#[path = "../../tests/gamepad/xbox.rs"]
mod tests;
