//! Decides which controllers make up each virtual gamepad.

mod mice;
mod order;
mod seat;

use std::io;

use crate::controller::State;
use crate::event::{Id, Order, PadId};
use crate::gamepad::{Gamepad, Mode};
use crate::grip::Grip;
use crate::layout;
use crate::mouse::Aim;
use crate::percent::Percent;
use crate::profile::Profile;
use crate::protocol::advertisement::Model;
use crate::protocol::power::Power;
use crate::protocol::vibration::{Rumble, Vibration};
use crate::status;

use mice::Mice;
pub use mice::Mouse;
pub use seat::Device;
use seat::Seat;

/// Strong enough to feel it on a table.
const FIND: Rumble = Rumble {
    strong: u16::MAX,
    weak: u16::MAX / 2,
};

/// Everyone who is playing. A player keeps their number until they leave.
pub struct Players<G> {
    seats: Vec<Option<Seat<G>>>,
    grip: Grip,
    /// For new players.
    mode: Mode,
    profile: Profile,
    create: Create<G>,
    mice: Mice,
    last_pad: PadId,
}

/// A virtual gamepad about to be created.
#[derive(Debug, Clone, Copy)]
pub struct NewPad {
    pub id: PadId,
    pub player: usize,
    pub mode: Mode,
}

type Create<G> = Box<dyn FnMut(NewPad) -> io::Result<G>>;

impl<G: Gamepad> Players<G> {
    /// `create` makes the virtual gamepads and `new_mouse` the virtual mice.
    pub fn new(
        create: impl FnMut(NewPad) -> io::Result<G> + 'static,
        new_mouse: impl FnMut() -> io::Result<Mouse> + 'static,
        grip: Grip,
        mode: Mode,
    ) -> Self {
        Self {
            seats: Vec::new(),
            grip,
            mode,
            profile: Profile::default(),
            create: Box::new(create),
            mice: Mice::new(new_mouse),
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
                seat.update(&self.profile, &mut self.mice)?;
            }
            return Ok(Some(model));
        }
        Ok(None)
    }

    pub fn moved(&mut self, id: Id, state: State) -> io::Result<()> {
        for seat in self.seats.iter_mut().flatten() {
            if let Some(device) = seat.devices.iter_mut().find(|d| d.id == id) {
                device.state = state;
                return seat.update(&self.profile, &mut self.mice);
            }
        }
        Ok(())
    }

    /// Shakes every controller behind a gamepad.
    pub fn vibrate(&mut self, pad: PadId, vibration: Vibration) {
        if let Some(seat) = self.seats.iter_mut().flatten().find(|s| s.pad == pad) {
            seat.vibration = vibration;
            seat.vibrate(self.profile.vibration);
        }
    }

    pub fn model(&self, id: Id) -> Option<Model> {
        let mut devices = self.seats.iter().flatten().flat_map(|s| &s.devices);
        devices.find(|d| d.id == id).map(|d| d.model)
    }

    pub fn set_power(&mut self, id: Id, power: Power) {
        if let Some(device) = self.device_mut(id) {
            device.power = Some(power);
        }
    }

    pub fn set_pace(&mut self, id: Id, hz: u16) {
        if let Some(device) = self.device_mut(id) {
            device.hz = Some(hz);
        }
    }

    pub fn set_paired(&mut self, id: Id) {
        if let Some(device) = self.device_mut(id) {
            device.paired = true;
        }
    }

    fn device_mut(&mut self, id: Id) -> Option<&mut Device> {
        let mut devices = self.seats.iter_mut().flatten().flat_map(|s| &mut s.devices);
        devices.find(|d| d.id == id)
    }

    /// Starts to pair the controllers of one player, or of everyone, that are not
    /// paired yet.
    pub fn pair(&mut self, player: Option<usize>) -> io::Result<()> {
        let is_chosen = |number| player.is_none_or(|p| p == number);
        let seats = (1..).zip(&self.seats).filter(|&(n, _)| is_chosen(n));
        let mut devices = seats
            .flat_map(|(_, seat)| seat)
            .flat_map(|seat| &seat.devices)
            .filter(|d| !d.paired)
            .peekable();
        if devices.peek().is_none() {
            return Err(refuse("there is no controller left to pair"));
        }
        devices.for_each(|d| d.order(Order::Pair));
        Ok(())
    }

    /// Shakes the controllers of a player, so that people know which ones they are.
    pub fn find(&self, player: usize, level: Percent) -> io::Result<()> {
        let seat = self.seat(player).ok_or_else(nobody)?;
        let shake = Vibration::from(FIND).scaled(level);
        seat.devices
            .iter()
            .for_each(|d| d.order(Order::Shake(shake)));
        Ok(())
    }

    /// Lets go of the controllers of a player.
    pub fn dismiss(&mut self, player: usize) -> io::Result<()> {
        self.seat(player).ok_or_else(nobody)?;
        self.seats[player - 1] = None;
        Ok(())
    }

    pub fn status(&self) -> Vec<status::Player> {
        let controller = |d: &Device| status::Controller {
            model: d.model,
            paired: d.paired,
            power: d.power,
            hz: d.hz,
        };
        let player = |(number, seat): (usize, &Option<Seat<G>>)| {
            let seat = seat.as_ref()?;
            let states = seat.devices.iter().map(|d| &d.state);
            let all = states.fold(State::default(), |a, b| layout::together(&a, b));
            Some(status::Player {
                number,
                mode: seat.mode,
                joined: seat.joined,
                controllers: seat.devices.iter().map(controller).collect(),
                input: status::Input {
                    buttons: all.buttons,
                    left: all.left_stick.into(),
                    right: all.right_stick.into(),
                },
                output: status::Input {
                    buttons: seat
                        .mode
                        .pressed(seat.sent.buttons, self.profile.xbox_letters),
                    left: seat.sent.left_stick.into(),
                    right: seat.sent.right_stick.into(),
                },
            })
        };
        (1..).zip(&self.seats).filter_map(player).collect()
    }

    /// Chooses the gamepad of players who come later.
    pub fn set_next_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    pub fn grip(&self) -> Grip {
        self.grip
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

    /// Changes the gamepad that games see for one player, or for everyone, now and
    /// from now on.
    pub fn set_mode(&mut self, mode: Mode, player: Option<usize>) -> io::Result<()> {
        let players = match player {
            Some(player) if self.seat(player).is_some() => player..=player,
            Some(_) => return Err(nobody()),
            None => {
                self.mode = mode;
                1..=self.seats.len()
            }
        };
        for player in players {
            if let Some(seat) = &mut self.seats[player - 1] {
                seat.usual_mode = mode;
            }
            self.give(player, mode)?;
        }
        self.refresh()
    }

    /// Why nobody can move the pointer, if someone tried.
    pub fn mouse_problem(&self) -> Option<&str> {
        self.mice.problem()
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// Changes how every controller behaves. The gamepad that a game needs replaces
    /// the ones in use until the game ends, unless a player chooses again.
    pub fn set_profile(&mut self, new: Profile) -> io::Result<()> {
        let old = std::mem::replace(&mut self.profile, new);
        if (&old.game, old.mode) != (&self.profile.game, self.profile.mode) {
            for player in 1..=self.seats.len() {
                let Some(seat) = self.seat(player) else {
                    continue;
                };
                self.give(player, self.profile.mode.unwrap_or(seat.usual_mode))?;
            }
        }
        self.refresh()
    }

    pub fn set_vibration(&mut self, level: Percent) -> io::Result<()> {
        self.profile.vibration = level;
        self.refresh()
    }

    /// Replaces the gamepad of a player, unless it is already of that kind.
    fn give(&mut self, player: usize, mode: Mode) -> io::Result<()> {
        if self.seat(player).is_none_or(|s| s.mode == mode) {
            return Ok(());
        }
        let (pad, gamepad) = self.new_pad(player, mode)?;
        if let Some(seat) = &mut self.seats[player - 1] {
            (seat.pad, seat.gamepad, seat.mode) = (pad, gamepad, mode);
            seat.vibration = Vibration::default();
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
        let free = self.seats.iter().position(Option::is_none);
        let index = free.unwrap_or(self.seats.len());
        let mode = self.profile.mode.unwrap_or(self.mode);
        let (pad, gamepad) = self.new_pad(index + 1, mode)?;
        if free.is_none() {
            self.seats.push(None);
        }
        self.seats[index] = Some(Seat {
            pad,
            gamepad,
            mode,
            usual_mode: self.mode,
            vibration: Vibration::default(),
            devices: vec![device],
            sent: State::default(),
            joined: false,
            aim: Aim::default(),
            mouse: None,
        });
        Ok(())
    }

    fn new_pad(&mut self, player: usize, mode: Mode) -> io::Result<(PadId, G)> {
        self.last_pad += 1;
        let id = self.last_pad;
        Ok((id, (self.create)(NewPad { id, player, mode })?))
    }

    /// Brings gamepads, lights and vibration up to date after a change of seats.
    fn refresh(&mut self) -> io::Result<()> {
        for (i, seat) in self.seats.iter_mut().enumerate() {
            let Some(seat) = seat else { continue };
            for device in &seat.devices {
                device.order(Order::ShowPlayer(i + 1));
            }
            seat.vibrate(self.profile.vibration);
            seat.update(&self.profile, &mut self.mice)?;
        }
        Ok(())
    }
}

fn nobody() -> io::Error {
    refuse("there is no such player")
}

fn refuse(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

#[cfg(test)]
#[path = "../tests/players.rs"]
mod tests;
