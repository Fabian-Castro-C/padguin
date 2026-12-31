//! The mouse that the desktop and games see.

use std::io;

use evdev::uinput::VirtualDevice;
use evdev::{
    AttributeSet, BusType, EventType, InputEvent, InputId, KeyCode, RelativeAxisCode as Axis,
};

use super::{Clicks, Pointer, Pointing};
use crate::uinput;

const BUTTONS: [(Clicks, KeyCode); 5] = [
    (Clicks::LEFT, KeyCode::BTN_LEFT),
    (Clicks::RIGHT, KeyCode::BTN_RIGHT),
    (Clicks::MIDDLE, KeyCode::BTN_MIDDLE),
    (Clicks::BACK, KeyCode::BTN_SIDE),
    (Clicks::FORWARD, KeyCode::BTN_EXTRA),
];
const AXES: [Axis; 4] = [
    Axis::REL_X,
    Axis::REL_Y,
    Axis::REL_WHEEL,
    Axis::REL_WHEEL_HI_RES,
];

/// Parts of a notch of the wheel, for programs that scroll smoothly.
const NOTCH: f32 = 120.0;

pub struct VirtualMouse {
    device: VirtualDevice,
    motion: Motion,
    clicks: Clicks,
}

impl VirtualMouse {
    pub fn new() -> io::Result<Self> {
        let keys: AttributeSet<KeyCode> = BUTTONS.iter().map(|&(_, key)| key).collect();
        let axes: AttributeSet<Axis> = AXES.into_iter().collect();
        let device = uinput::builder()?
            .name("padguin mouse")
            .input_id(InputId::new(BusType::BUS_VIRTUAL, 0, 0, 0))
            .with_keys(&keys)?
            .with_relative_axes(&axes)?
            .build()?;
        Ok(Self {
            device,
            motion: Motion::default(),
            clicks: Clicks::default(),
        })
    }
}

impl Pointer for VirtualMouse {
    fn update(&mut self, pointing: &Pointing) -> io::Result<()> {
        let before = std::mem::replace(&mut self.clicks, pointing.clicks);
        let changed = BUTTONS.iter().filter_map(|&(click, key)| {
            let held = pointing.clicks.contains(click);
            let is_new = held != before.contains(click);
            is_new.then(|| InputEvent::new(EventType::KEY.0, key.0, held.into()))
        });
        let moved = self.motion.advance(pointing).into_iter();
        let moved = moved
            .filter(|&(_, steps)| steps != 0)
            .map(|(axis, steps)| InputEvent::new(EventType::RELATIVE.0, axis.0, steps));
        let events: Vec<InputEvent> = moved.chain(changed).collect();
        if events.is_empty() {
            return Ok(());
        }
        self.device.emit(&events)
    }
}

/// Keeps the parts of a step that are still too small to send.
#[derive(Debug, Default)]
struct Motion {
    x: f32,
    y: f32,
    wheel: f32,
    /// Parts since the last whole notch.
    notch: i32,
}

impl Motion {
    fn advance(&mut self, pointing: &Pointing) -> [(Axis, i32); 4] {
        let wheel = whole(&mut self.wheel, pointing.scroll * NOTCH);
        self.notch += wheel;
        let notches = self.notch / NOTCH as i32;
        self.notch %= NOTCH as i32;
        [
            (Axis::REL_X, whole(&mut self.x, pointing.x)),
            (Axis::REL_Y, whole(&mut self.y, pointing.y)),
            (Axis::REL_WHEEL, notches),
            (Axis::REL_WHEEL_HI_RES, wheel),
        ]
    }
}

/// Adds to `rest` and takes the whole steps out of it.
fn whole(rest: &mut f32, more: f32) -> i32 {
    *rest += more;
    let steps = rest.trunc();
    *rest -= steps;
    steps as i32
}

#[cfg(test)]
#[path = "../../tests/mouse/device.rs"]
mod tests;
