//! `sw2pad run`: turn controllers into virtual gamepads until interrupted.

use std::convert::Infallible;
use std::io;
use std::sync::mpsc::{Sender, channel};

use super::{INSTALL, Result};
use crate::bluetooth::link;
use crate::cemuhook::{self, Cemuhook};
use crate::config::Change;
use crate::event::Event;
use crate::gamepad::{self, Gamepad, Mode};
use crate::mouse::VirtualMouse;
use crate::players::{Device, Grip, Mouse, NewPad, Players};
use crate::profile::Profile;
use crate::request::Request;
use crate::settings::{self, Setting};
use crate::status::{Emulators, Status};
use crate::{config, control, radio};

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
        cemuhook,
        cemuhook_settings: cemuhook::Settings::default(),
        cemuhook_problem: None,
        radio_problem: None,
        config_problem: None,
    };
    config::watch(sender.clone());
    radio::start(sender);
    loop {
        server.handle(events.recv()?)?;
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
    cemuhook: Cemuhook,
    cemuhook_settings: cemuhook::Settings,
    cemuhook_problem: Option<String>,
    radio_problem: Option<String>,
    config_problem: Option<String>,
}

impl Server {
    fn handle(&mut self, event: Event) -> Result<()> {
        let players = &mut self.players;
        match event {
            Event::Moved { id, state } => players.moved(id, state)?,
            Event::Vibrated { pad, vibration } => players.vibrate(pad, vibration),
            Event::Powered { id, power } => players.set_power(id, power),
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
                players
                    .connect(Device::new(id, model, paired, orders))
                    .map_err(|e| format!("cannot create a virtual gamepad: {e}"))?;
                println!("{} connected.\n{}\n", model.label(), self.status());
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
                if self.radio_problem.as_ref() != Some(&reason) {
                    println!("Bluetooth is not working: {reason}. Trying again...\n");
                }
                self.radio_problem = Some(reason);
            }
            Event::RadioRecovered => {
                println!("Bluetooth works again.\n");
                self.radio_problem = None;
            }
            Event::Configured { profile, problem } => self.configure(profile, problem)?,
            Event::Requested { request, reply } => {
                let result = self.apply(request).map_err(|e| e.to_string());
                if result.is_ok() && request != Request::Status {
                    println!("{}\n", self.status());
                }
                // The client may have given up waiting.
                let _ = reply.send(result.map(|()| self.status()));
            }
        }
        Ok(())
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
                self.configure_cemuhook(cemuhook::Settings {
                    enabled,
                    ..self.cemuhook_settings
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

    fn configure(&mut self, mut profile: Profile, problem: Option<String>) -> Result<()> {
        if let Some(problem) = problem
            .as_ref()
            .filter(|p| self.config_problem.as_ref() != Some(p))
        {
            println!("Keeping the last good settings. {problem}\n");
        }
        self.config_problem = problem;
        profile.mode = profile.mode.map(usable);
        self.configure_cemuhook(profile.cemuhook);
        let is_new_game = profile.game != self.players.profile().game;
        self.players.set_profile(profile)?;
        if is_new_game {
            println!("{}\n", self.status());
        }
        Ok(())
    }

    /// Controllers work without it, so a problem is only worth a line.
    fn configure_cemuhook(&mut self, settings: cemuhook::Settings) {
        let result = self.cemuhook.configure(settings);
        let problem = result.err().map(|e| {
            let port = settings.port.get();
            format!("Emulators cannot read the motion of controllers: port {port}: {e}\n")
        });
        if let Some(problem) = &problem
            && self.cemuhook_problem.as_ref() != Some(problem)
        {
            println!("{problem}");
        }
        self.cemuhook_settings = settings;
        self.cemuhook_problem = problem;
    }

    fn emulators(&self) -> Emulators {
        let cemuhook::Settings { enabled, port } = self.cemuhook_settings;
        match self.cemuhook_problem {
            _ if !enabled => Emulators::Off,
            Some(_) => Emulators::Blocked(port.get()),
            None => Emulators::Ready(port.get()),
        }
    }

    fn status(&self) -> Status {
        Status {
            players: self.players.status(),
            problems: [&self.radio_problem, &self.config_problem]
                .into_iter()
                .flatten()
                .cloned()
                .collect(),
            game: self.players.profile().game.clone(),
            vibration: self.players.profile().vibration,
            emulators: self.emulators(),
        }
    }

    fn name(&self, id: u32) -> &'static str {
        self.players.model(id).map_or("A controller", |m| m.label())
    }
}

/// Falls back to a gamepad that this user may create. Asked again every time,
/// because access can arrive a moment after sw2pad starts with the session.
fn usable(mode: Mode) -> Mode {
    match mode.check() {
        Ok(()) => mode,
        Err(e) => {
            println!("No {} gamepads: {e}. {INSTALL}\n", mode.label());
            Mode::Xbox360
        }
    }
}

fn remember(setting: impl Setting) {
    if let Err(e) = settings::save(setting) {
        println!("Could not remember this choice: {e}");
    }
}
