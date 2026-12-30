//! Decides which controllers make up each virtual gamepad.

use std::fmt;
use std::io;
use std::sync::mpsc::Sender;

use crate::controller::State;
use crate::event::{Id, Order, PadId};
use crate::gamepad::Gamepad;
use crate::layout;
use crate::protocol::advertisement::Model;
use crate::protocol::vibration::Rumble;

/// What to do with a left and a right Joy-Con.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Grip {
    /// Use them as one controller.
    #[default]
    Joined,
    /// Use each one sideways, as its own controller.
    Separate,
}

pub struct Device {
    id: Id,
    model: Model,
    state: State,
    orders: Sender<Order>,
}

impl Device {
    pub fn new(id: Id, model: Model, orders: Sender<Order>) -> Self {
        Self {
            id,
            model,
            state: State::default(),
            orders,
        }
    }

    fn order(&self, order: Order) {
        // Fails only if it just disconnected, which has its own event.
        let _ = self.orders.send(order);
    }
}

struct Seat<G> {
    pad: PadId,
    gamepad: G,
    rumble: Rumble,
    /// Never empty. Has two only if joined, with the left Joy-Con first.
    devices: Vec<Device>,
    /// Stays true while one half is missing, so that a short dropout does not
    /// turn the other half sideways in the middle of a game.
    joined: bool,
}

impl<G: Gamepad> Seat<G> {
    fn update(&mut self) -> io::Result<()> {
        let state = match &self.devices[..] {
            [device] if !self.joined => layout::alone(device.model, &device.state),
            devices => devices
                .iter()
                .fold(State::default(), |all, d| layout::together(&all, &d.state)),
        };
        self.gamepad.update(&state)
    }

    fn lone_joycon(&self) -> Option<Model> {
        let model = self.devices[0].model;
        (!self.joined && model.is_joycon()).then_some(model)
    }

    fn add_half(&mut self, device: Device) {
        self.joined = true;
        self.devices.push(device);
        self.devices.sort_by_key(|d| d.model != Model::JoyConLeft);
    }

    fn lacks_half(&self, model: Model) -> bool {
        self.joined && model.is_joycon() && self.devices.iter().all(|d| d.model != model)
    }
}

/// Everyone who is playing. A player keeps their number until they leave.
pub struct Players<G> {
    seats: Vec<Option<Seat<G>>>,
    grip: Grip,
    create: Create<G>,
    last_pad: PadId,
}

type Create<G> = Box<dyn FnMut(PadId) -> io::Result<G>>;

impl<G: Gamepad> Players<G> {
    /// `create` makes a virtual gamepad with the given ID.
    pub fn new(create: impl FnMut(PadId) -> io::Result<G> + 'static, grip: Grip) -> Self {
        Self {
            seats: Vec::new(),
            grip,
            create: Box::new(create),
            last_pad: 0,
        }
    }

    pub fn connect(&mut self, device: Device) -> io::Result<()> {
        match self.seat_waiting_for(device.model) {
            Some(seat) => seat.add_half(device),
            None => self.sit(device)?,
        }
        self.refresh()
    }

    /// Returns what left, or `None` if it was not playing.
    pub fn disconnect(&mut self, id: Id) -> io::Result<Option<Model>> {
        for place in &mut self.seats {
            let Some(seat) = place else { continue };
            let Some(i) = seat.devices.iter().position(|d| d.id == id) else {
                continue;
            };
            let model = seat.devices.remove(i).model;
            if seat.devices.is_empty() {
                *place = None;
            } else {
                seat.update()?;
            }
            return Ok(Some(model));
        }
        Ok(None)
    }

    pub fn moved(&mut self, id: Id, state: State) -> io::Result<()> {
        for seat in self.seats.iter_mut().flatten() {
            if let Some(device) = seat.devices.iter_mut().find(|d| d.id == id) {
                device.state = state;
                return seat.update();
            }
        }
        Ok(())
    }

    /// Shakes every controller behind a gamepad.
    pub fn rumble(&mut self, pad: PadId, rumble: Rumble) {
        if let Some(seat) = self.seats.iter_mut().flatten().find(|s| s.pad == pad) {
            seat.rumble = rumble;
            for device in &seat.devices {
                device.order(Order::Rumble(rumble));
            }
        }
    }

    pub fn model(&self, id: Id) -> Option<Model> {
        let mut devices = self.seats.iter().flatten().flat_map(|s| &s.devices);
        devices.find(|d| d.id == id).map(|d| d.model)
    }

    /// Joins or splits every Joy-Con, now and from now on.
    pub fn set_grip(&mut self, grip: Grip) -> io::Result<()> {
        self.grip = grip;
        match grip {
            Grip::Joined => {
                while let (Some(left), Some(right)) =
                    (self.lone(Model::JoyConLeft), self.lone(Model::JoyConRight))
                {
                    self.join(left, right)?;
                }
            }
            Grip::Separate => {
                for player in 1..=self.seats.len() {
                    if self.seat(player).is_some_and(|s| s.joined) {
                        self.split(player)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Joins two players, who keep the lower number.
    pub fn join(&mut self, a: usize, b: usize) -> io::Result<()> {
        let lone = |player| self.seat(player).and_then(|s| s.lone_joycon());
        match (lone(a), lone(b)) {
            (Some(x), Some(y)) if x != y => {}
            _ => return Err(refuse("can only join a left and a right Joy-Con")),
        }
        let moving = self.seats[a.max(b) - 1].take();
        let staying = self.seats[a.min(b) - 1].as_mut();
        if let (Some(moving), Some(staying)) = (moving, staying) {
            moving.devices.into_iter().for_each(|d| staying.add_half(d));
        }
        self.refresh()
    }

    /// Splits a player in two. The left Joy-Con keeps the number.
    pub fn split(&mut self, player: usize) -> io::Result<()> {
        let index = player.wrapping_sub(1);
        let seat = self.seats.get_mut(index).and_then(Option::as_mut);
        let seat = seat
            .filter(|s| s.joined)
            .ok_or_else(|| refuse("that player does not have joined Joy-Con"))?;
        seat.joined = false;
        for device in seat.devices.split_off(1) {
            self.sit(device)?;
        }
        self.refresh()
    }

    fn seat(&self, player: usize) -> Option<&Seat<G>> {
        self.seats.get(player.checked_sub(1)?)?.as_ref()
    }

    /// The first player who has only this Joy-Con.
    fn lone(&self, model: Model) -> Option<usize> {
        let is_it = |s: &Option<Seat<G>>| s.as_ref().and_then(Seat::lone_joycon) == Some(model);
        self.seats.iter().position(is_it).map(|i| i + 1)
    }

    fn seat_waiting_for(&mut self, model: Model) -> Option<&mut Seat<G>> {
        let may_join = self.grip == Grip::Joined && model.is_joycon();
        let is_match = |s: &Seat<G>| may_join && s.lone_joycon().is_some_and(|m| m != model);
        let seats = || self.seats.iter().enumerate();
        let find = |wanted: &dyn Fn(&Seat<G>) -> bool| {
            seats()
                .find(|(_, s)| s.as_ref().is_some_and(wanted))
                .map(|(i, _)| i)
        };
        let index = find(&|s| s.lacks_half(model)).or_else(|| find(&is_match))?;
        self.seats[index].as_mut()
    }

    /// Gives a device its own gamepad, in the first free place.
    fn sit(&mut self, device: Device) -> io::Result<()> {
        self.last_pad += 1;
        let seat = Some(Seat {
            pad: self.last_pad,
            gamepad: (self.create)(self.last_pad)?,
            rumble: Rumble::default(),
            devices: vec![device],
            joined: false,
        });
        match self.seats.iter_mut().find(|s| s.is_none()) {
            Some(free) => *free = seat,
            None => self.seats.push(seat),
        }
        Ok(())
    }

    /// Brings gamepads, lights and vibration up to date after a change of seats.
    fn refresh(&mut self) -> io::Result<()> {
        for (i, seat) in self.seats.iter_mut().enumerate() {
            let Some(seat) = seat else { continue };
            for device in &seat.devices {
                device.order(Order::ShowPlayer(i + 1));
                device.order(Order::Rumble(seat.rumble));
            }
            seat.update()?;
        }
        Ok(())
    }
}

impl<G> fmt::Display for Players<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut lines = Vec::new();
        for (i, seat) in self.seats.iter().enumerate() {
            let Some(seat) = seat else { continue };
            let names: Vec<&str> = seat.devices.iter().map(|d| d.model.name()).collect();
            lines.push(format!("  Player {}: {}", i + 1, names.join(" + ")));
        }
        if lines.is_empty() {
            lines.push("  No controllers connected".into());
        }
        write!(f, "{}", lines.join("\n"))
    }
}

fn refuse(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

#[cfg(test)]
mod tests;
