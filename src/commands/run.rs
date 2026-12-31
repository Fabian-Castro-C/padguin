//! `padguin run`: turn controllers into virtual gamepads until interrupted.

mod modes;
mod port;
mod problems;

use std::convert::Infallible;
use std::io;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::time::Instant;

use super::{INSTALL, Result};
use crate::bluetooth::link;
use crate::cemuhook::{self, Cemuhook};
use crate::config::Change;
use crate::event::Event;
use crate::gamepad::{self, Gamepad, Mode};
use crate::grip::Grip;
use crate::mouse::VirtualMouse;
use crate::players::{Device, Mouse, NewPad, Players};
use crate::profile::Profile;
use crate::request::Request;
use crate::settings::{self, Setting};
use crate::status::Status;
use crate::{config, control, radio};
use modes::usable;
use port::Port;
use problems::{Part, Problems};

pub fn run() -> Result<Infallible> {
    let (sender, events) = channel();
    control::listen(sender.clone())?;
    if !link::helper_is_installed() {
        println!("The link helper is missing, so controllers will be slow and may not wake.");
        println!("{INSTALL}\n");
    }
    println!("Press any button on a paired controller, or hold Sync on another.\n");

    let mode = settings::load();
    let cemuhook = Cemuhook::default();
    let create = gamepads(sender.clone(), cemuhook.clone());
    let mut server = Server {
        players: Players::new(create, mouse, settings::load(), mode),
        mode,
        port: Port::new(cemuhook),
        problems: Problems::default(),
    };
    config::watch(sender.clone());
    radio::start(sender);
    loop {
        match events.recv_timeout(port::RETRY_EVERY) {
            Ok(event) => server.handle(event)?,
            Err(RecvTimeoutError::Timeout) => {}
            Err(e @ RecvTimeoutError::Disconnected) => return Err(e.into()),
        }
        note(server.port.retry(Instant::now()));
    }
}

type Pad = Box<dyn Gamepad>;

/// Makes gamepads that report their vibration as events, and what they do to emulators.
fn gamepads(events: Sender<Event>, cemuhook: Cemuhook) -> impl FnMut(NewPad) -> io::Result<Pad> {
    move |new| {
        let events = events.clone();
        let gamepad = gamepad::create(new.mode, new.player, move |vibration| {
            // Fails only if the program is ending.
            let _ = events.send(Event::Vibrated {
                pad: new.id,
                vibration,
            });
        })?;
        Ok(Box::new(cemuhook.share(gamepad, new)))
    }
}

fn mouse() -> io::Result<Mouse> {
    Ok(Box::new(VirtualMouse::new()?))
}

struct Server {
    players: Players<Pad>,
    /// What the user wants for new players.
    mode: Mode,
    port: Port,
    problems: Problems,
}

impl Server {
    fn handle(&mut self, event: Event) -> Result<()> {
        let players = &mut self.players;
        match event {
            Event::Moved { id, state } => players.moved(id, state)?,
            Event::Vibrated { pad, vibration } => players.vibrate(pad, vibration),
            Event::Powered { id, power } => players.set_power(id, power),
            Event::Paced { id, hz } => players.set_pace(id, hz),
            Event::Paired { id } => {
                players.set_paired(id);
                println!("{} paired. Any button connects it now.\n", self.name(id));
            }
            Event::Connected {
                id,
                model,
                paired,
                orders,
            } => {
                players.set_next_mode(usable(self.mode));
                // Without a gamepad it hangs up, and can call again.
                let result = players.connect(Device::new(id, model, paired, orders));
                if self.has_gamepad(result) {
                    println!("{} connected.\n{}\n", model.label(), self.status());
                }
            }
            Event::Disconnected { id, reason } => {
                if let Some(model) = players.disconnect(id)? {
                    let (name, status) = (model.label(), self.status());
                    println!("{name} disconnected: {reason}\n{status}\n");
                }
            }
            Event::CouldNotConnect { model, reason } => {
                println!("Could not connect to {}: {reason}\n", model.label());
            }
            Event::Slow { id, hz } => {
                let name = self.name(id);
                println!("{name} has a slow connection: {hz:.0} Hz instead of 133.\n");
            }
            Event::RadioFailed(reason) => {
                if self.problems.set(Part::Radio, Some(&reason)) {
                    println!("Bluetooth is not working: {reason}. Trying again...\n");
                }
            }
            Event::RadioRecovered => {
                println!("Bluetooth works again.\n");
                self.problems.set(Part::Radio, None);
            }
            Event::Configured { profile, problem } => self.configure(profile, problem),
            Event::Requested { request, reply } => {
                let result = self.apply(request).map_err(|e| e.to_string());
                if result.is_ok() && request != Request::Status {
                    println!("{}\n", self.status());
                }
                // The client may have given up waiting.
                let _ = reply.send(result.map(|()| self.status()));
            }
        }
        self.look_at_mouse();
        Ok(())
    }

    /// Whether players have the gamepad that they need. The rest works without it.
    fn has_gamepad(&mut self, result: io::Result<()>) -> bool {
        let problem = result.err();
        let problem = problem.map(|e| format!("cannot create a virtual gamepad: {e}"));
        if self.problems.set(Part::Gamepad, problem.as_deref())
            && let Some(problem) = &problem
        {
            println!("Error: {problem}\n");
        }
        problem.is_none()
    }

    fn look_at_mouse(&mut self) {
        let problem = self.players.mouse_problem();
        let problem = problem.map(|e| format!("cannot move the pointer: {e}"));
        if self.problems.set(Part::Mouse, problem.as_deref())
            && let Some(problem) = problem
        {
            println!("Error: {problem}\n");
        }
    }

    fn apply(&mut self, request: Request) -> io::Result<()> {
        let players = &mut self.players;
        match request {
            Request::Status => Ok(()),
            Request::Join(Some((a, b))) => players.join(a, b),
            Request::Join(None) => players.set_grip(Grip::Joined).map(|()| {
                remember(Grip::Joined);
            }),
            Request::Split(Some(player)) => players.split(player),
            Request::Split(None) => players.set_grip(Grip::Separate).map(|()| {
                remember(Grip::Separate);
            }),
            Request::Move(player, number) => players.renumber(player, number),
            Request::Mode(mode, player) => {
                mode.check()?;
                players.set_mode(mode, player)?;
                if player.is_none() {
                    self.mode = mode;
                    remember(mode);
                }
                Ok(())
            }
            Request::Vibration(level) => {
                let game = players.profile().game.as_ref();
                let key = game.and_then(|g| g.key.as_deref());
                config::set_vibration(&config::path()?, key, level)?;
                players.set_vibration(level)
            }
            Request::Cemuhook(enabled) => {
                config::change(&config::path()?, None, &Change::Cemuhook(enabled))?;
                self.open_port(cemuhook::Settings {
                    enabled,
                    ..self.port.settings()
                });
                Ok(())
            }
            // Without the helper, a paired controller may ignore this computer and
            // would no longer wake its console either.
            Request::Pair(_) if !link::helper_is_installed() => Err(io::Error::other(format!(
                "pairing needs the link helper. {INSTALL}"
            ))),
            Request::Pair(player) => players.pair(player),
            Request::Find(player, level) => players.find(player, level),
            Request::Disconnect(player) => players.dismiss(player),
        }
    }

    fn configure(&mut self, mut profile: Profile, problem: Option<String>) {
        if self.problems.set(Part::Config, problem.as_deref())
            && let Some(problem) = problem
        {
            println!("Keeping the last good settings. {problem}\n");
        }
        profile.mode = profile.mode.map(usable);
        self.open_port(profile.cemuhook);
        let is_new_game = profile.game != self.players.profile().game;
        let result = self.players.set_profile(profile);
        self.has_gamepad(result);
        if is_new_game {
            println!("{}\n", self.status());
        }
    }

    fn open_port(&mut self, settings: cemuhook::Settings) {
        note(self.port.configure(settings, Instant::now()));
    }

    fn status(&self) -> Status {
        Status {
            players: self.players.status(),
            mode: self.mode,
            grip: self.players.grip(),
            problems: self.problems.list(),
            game: self.players.profile().game.clone(),
            vibration: self.players.profile().vibration,
            emulators: self.port.state(),
        }
    }

    fn name(&self, id: u32) -> &'static str {
        self.players.model(id).map_or("A controller", |m| m.label())
    }
}

fn note(news: Option<String>) {
    if let Some(news) = news {
        println!("{news}\n");
    }
}

fn remember(setting: impl Setting) {
    if let Err(e) = settings::save(setting) {
        println!("Could not remember this choice: {e}");
    }
}
