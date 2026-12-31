//! `sw2pad run`: turn controllers into virtual gamepads until interrupted.

use std::convert::Infallible;
use std::sync::mpsc::channel;

use super::{INSTALL, Result};
use crate::bluetooth::link;
use crate::control::{self, Request};
use crate::event::Event;
use crate::gamepad::{self, Gamepad, Mode};
use crate::players::{Device, Grip, NewPad, Players};
use crate::radio;
use crate::settings::{self, Setting};

pub fn run() -> Result<Infallible> {
    let (sender, events) = channel();
    control::listen(sender.clone())?;
    if !link::helper_is_installed() {
        println!("The link helper is missing, so controllers will be slow and may not wake.");
        println!("{INSTALL}\n");
    }
    let mut mode: Mode = settings::load();
    if let Err(e) = mode.check() {
        println!("No {} gamepads: {e}.\n{INSTALL}", mode.label());
        mode = Mode::Xbox;
        println!(
            "Using {} ones meanwhile, without gyroscope.\n",
            mode.label()
        );
    }
    println!("Press any button on a paired controller, or hold Sync on another.");
    println!("Press Ctrl+C to quit.\n");

    let rumbles = sender.clone();
    let create = move |NewPad {
                           id: pad,
                           player,
                           mode,
                       }| {
        let rumbles = rumbles.clone();
        gamepad::create(mode, player, move |rumble| {
            // Fails only if the program is ending.
            let _ = rumbles.send(Event::Rumbled { pad, rumble });
        })
    };
    let mut players = Players::new(create, settings::load(), mode);
    radio::start(sender);
    loop {
        match events.recv()? {
            Event::Moved { id, state } => players.moved(id, state)?,
            Event::Rumbled { pad, rumble } => players.rumble(pad, rumble),
            Event::Connected { id, model, orders } => {
                players
                    .connect(Device::new(id, model, orders))
                    .map_err(|e| format!("cannot create a virtual gamepad: {e}"))?;
                println!("{} connected.\n{players}\n", model.name());
            }
            Event::Disconnected { id, reason } => {
                if let Some(model) = players.disconnect(id)? {
                    println!("{} disconnected: {reason}\n{players}\n", model.name());
                }
            }
            Event::CouldNotConnect { model, reason } => {
                println!("Could not connect to {}: {reason}\n", model.name());
            }
            Event::Slow { id, hz } => {
                let name = players.model(id).map_or("A controller", |m| m.name());
                println!("{name} has a slow connection: {hz:.0} Hz instead of 133.\n");
            }
            Event::RadioFailed(reason) => return Err(reason.into()),
            Event::Requested { request, reply } => {
                let result = apply(request, &mut players);
                if result.is_ok() {
                    println!("{players}\n");
                }
                // The client may have given up waiting.
                let _ = reply.send(result);
            }
        }
    }
}

fn apply<G: Gamepad>(
    request: Request,
    players: &mut Players<G>,
) -> std::result::Result<String, String> {
    match request {
        Request::Join(None) => change_grip(players, Grip::Joined),
        Request::Split(None) => change_grip(players, Grip::Separate),
        Request::Join(Some((a, b))) => players.join(a, b),
        Request::Split(Some(player)) => players.split(player),
        Request::Mode(mode, player) => change_mode(players, mode, player),
    }
    .map_err(|e| e.to_string())?;
    Ok(players.to_string())
}

fn change_grip<G: Gamepad>(players: &mut Players<G>, grip: Grip) -> std::io::Result<()> {
    players.set_grip(grip)?;
    remember(grip);
    Ok(())
}

fn change_mode<G: Gamepad>(
    players: &mut Players<G>,
    mode: Mode,
    player: Option<usize>,
) -> std::io::Result<()> {
    mode.check()?;
    players.set_mode(mode, player)?;
    if player.is_none() {
        remember(mode);
    }
    Ok(())
}

fn remember(setting: impl Setting) {
    if let Err(e) = settings::save(setting) {
        println!("Could not remember this choice: {e}");
    }
}
