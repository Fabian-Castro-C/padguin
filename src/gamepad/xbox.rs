//! An Xbox 360 gamepad, laid out exactly like the kernel's `xpad` driver.

use std::io;

use evdev::uinput::VirtualDevice;
use evdev::{
    AbsInfo, AbsoluteAxisCode, AttributeSet, BusType, EventType, InputEvent, InputId, KeyCode,
    UinputAbsSetup,
};

use super::Gamepad;
use crate::controller::State;
use crate::protocol::buttons::Buttons;

/// Buttons go by position, as in Switch2Connect: the bottom one is A on an Xbox
/// gamepad and B on a Nintendo one.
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

const TRIGGER_MAX: i32 = 255;
const EVENTS: usize = KEYS.len() + STICKS.len() + TRIGGERS.len() + DPAD.len();

/// Kind, code and value of an input event.
type Event = (EventType, u16, i32);

pub struct XboxPad {
    device: VirtualDevice,
    last: [Event; EVENTS],
}

impl XboxPad {
    pub fn new() -> io::Result<Self> {
        let keys: AttributeSet<KeyCode> = KEYS.iter().map(|&(key, _)| key).collect();
        let mut builder = VirtualDevice::builder()?
            .name("Microsoft X-Box 360 pad")
            .input_id(InputId::new(BusType::BUS_USB, 0x045E, 0x028E, 0x0110))
            .with_keys(&keys)?;
        let stick = AbsInfo::new(0, i16::MIN.into(), i16::MAX.into(), 16, 128, 0);
        let trigger = AbsInfo::new(0, 0, TRIGGER_MAX, 0, 0, 0);
        let dpad = AbsInfo::new(0, -1, 1, 0, 0, 0);
        for (axes, info) in [(&STICKS[..], stick), (&TRIGGERS, trigger), (&DPAD, dpad)] {
            for &axis in axes {
                builder = builder.with_absolute_axis(&UinputAbsSetup::new(axis, info))?;
            }
        }
        Ok(Self {
            device: builder.build()?,
            last: translate(&State::default()),
        })
    }
}

impl Gamepad for XboxPad {
    /// Sends what changed since the last update, as a single event packet.
    fn update(&mut self, state: &State) -> io::Result<()> {
        let events = translate(state);
        let changed: Vec<InputEvent> = events
            .iter()
            .zip(&self.last)
            .filter(|(new, old)| new != old)
            .map(|(&(kind, code, value), _)| InputEvent::new(kind.0, code, value))
            .collect();
        if !changed.is_empty() {
            self.device.emit(&changed)?;
            self.last = events;
        }
        Ok(())
    }
}

fn translate(state: &State) -> [Event; EVENTS] {
    let held = |button| i32::from(state.buttons.contains(button));
    let axes = [
        // Linux counts down as positive.
        stick(state.left_stick.x),
        stick(-state.left_stick.y),
        stick(state.right_stick.x),
        stick(-state.right_stick.y),
        held(Buttons::ZL) * TRIGGER_MAX,
        held(Buttons::ZR) * TRIGGER_MAX,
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
mod tests;
