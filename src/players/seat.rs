//! A place at the table: one virtual gamepad and the controllers behind it.

use std::io;
use std::sync::mpsc::Sender;
use std::time::Instant;

use super::mice::{Mice, Mouse};
use crate::controller::State;
use crate::event::{Id, Order, PadId};
use crate::gamepad::{Gamepad, Mode};
use crate::layout;
use crate::mouse::{Aim, Pointing, Table};
use crate::percent::Percent;
use crate::profile::Profile;
use crate::protocol::advertisement::Model;
use crate::protocol::power::Power;
use crate::protocol::vibration::Vibration;

pub struct Device {
    pub(super) id: Id,
    pub(super) model: Model,
    pub(super) state: State,
    pub(super) paired: bool,
    pub(super) power: Option<Power>,
    /// Readings per second.
    pub(super) hz: Option<u16>,
    table: Table,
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
            hz: None,
            table: Table::default(),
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
    /// What its gamepad got last.
    pub(super) sent: State,
    /// Stays true while one half is missing, so that a short dropout does not
    /// turn the other half sideways in the middle of a game.
    pub(super) joined: bool,
    pub(super) aim: Aim,
    /// Appears when this player first needs one.
    pub(super) mouse: Option<Mouse>,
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

    pub(super) fn update(&mut self, profile: &Profile, mice: &mut Mice) -> io::Result<()> {
        let mut pointing: Option<Pointing> = None;
        let mut point = |more: Option<Pointing>| {
            pointing = match (pointing, more) {
                (Some(all), Some(more)) => Some(all.and(more)),
                (all, more) => all.or(more),
            }
        };
        let mut all = State::default();
        for device in &mut self.devices {
            let mut state = device.state;
            point(device.table.take(device.model, &mut state, &profile.mouse));
            all = if self.joined {
                layout::together(&all, &state)
            } else {
                layout::alone(device.model, &state)
            };
        }
        point(self.aim.follow(&all, &profile.mouse));
        point(profile.buttons.has_clicks().then(|| Pointing {
            clicks: profile.buttons.clicks(all.buttons),
            ..Pointing::default()
        }));
        self.point(pointing, mice)?;
        all.buttons = profile.buttons.apply(all.buttons);
        self.gamepad.match_letters(profile.xbox_letters);
        self.sent = all;
        self.gamepad.update(&all)
    }

    /// `None` also lets go of every button of the mouse.
    fn point(&mut self, pointing: Option<Pointing>, mice: &mut Mice) -> io::Result<()> {
        if self.mouse.is_none() && pointing.is_some() {
            self.mouse = mice.create(Instant::now());
        }
        match &mut self.mouse {
            Some(mouse) => mouse.update(&pointing.unwrap_or_default()),
            None => Ok(()),
        }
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
