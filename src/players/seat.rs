//! A place at the table: one virtual gamepad and the controllers behind it.

use std::io;
use std::sync::mpsc::Sender;

use crate::controller::State;
use crate::event::{Id, Order, PadId};
use crate::gamepad::{Gamepad, Mode};
use crate::layout;
use crate::percent::Percent;
use crate::protocol::advertisement::Model;
use crate::protocol::power::Power;
use crate::protocol::vibration::Vibration;
use crate::remap::Remap;

pub struct Device {
    pub(super) id: Id,
    pub(super) model: Model,
    pub(super) state: State,
    pub(super) paired: bool,
    pub(super) power: Option<Power>,
    orders: Sender<Order>,
}

impl Device {
    pub fn new(id: Id, model: Model, paired: bool, orders: Sender<Order>) -> Self {
        Self {
            id,
            model,
            state: State::default(),
            paired,
            power: None,
            orders,
        }
    }

    pub(super) fn order(&self, order: Order) {
        // Fails only if it just disconnected, which has its own event.
        let _ = self.orders.send(order);
    }
}

pub(super) struct Seat<G> {
    pub(super) pad: PadId,
    pub(super) gamepad: G,
    pub(super) mode: Mode,
    /// What the player goes back to after a game that needs another one.
    pub(super) usual_mode: Mode,
    /// As the game wants it.
    pub(super) vibration: Vibration,
    /// Never empty. Has two only if joined, with the left Joy-Con first.
    pub(super) devices: Vec<Device>,
    /// Stays true while one half is missing, so that a short dropout does not
    /// turn the other half sideways in the middle of a game.
    pub(super) joined: bool,
}

impl<G: Gamepad> Seat<G> {
    /// Shakes every controller of this player.
    pub(super) fn vibrate(&self, level: Percent) {
        let vibration = self.vibration.scaled(level);
        // A Joy-Con on its own shakes for the side that is missing too.
        let vibration = match &self.devices[..] {
            [device] if device.model.is_joycon() => vibration.merged(),
            _ => vibration,
        };
        for device in &self.devices {
            device.order(Order::Vibrate(vibration));
        }
    }

    pub(super) fn update(&mut self, remap: &Remap) -> io::Result<()> {
        let mut state = match &self.devices[..] {
            [device] if !self.joined => layout::alone(device.model, &device.state),
            devices => devices
                .iter()
                .fold(State::default(), |all, d| layout::together(&all, &d.state)),
        };
        state.buttons = remap.apply(state.buttons);
        self.gamepad.update(&state)
    }

    pub(super) fn lone_joycon(&self) -> Option<Model> {
        let model = self.devices[0].model;
        (!self.joined && model.is_joycon()).then_some(model)
    }

    pub(super) fn add_half(&mut self, device: Device) {
        self.joined = true;
        self.devices.push(device);
        self.devices.sort_by_key(|d| d.model != Model::JoyConLeft);
    }

    pub(super) fn lacks_half(&self, model: Model) -> bool {
        self.joined && model.is_joycon() && self.devices.iter().all(|d| d.model != model)
    }
}
