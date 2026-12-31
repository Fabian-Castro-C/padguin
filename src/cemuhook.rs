//! Lets emulators read the motion, buttons and sticks of the first four players,
//! whatever gamepad games see.
//!
//! They ask for it with the Cemuhook protocol, also called DSU, which is described
//! at <https://v1993.github.io/cemuhook-protocol/>.

mod answer;
mod clients;
mod desk;
mod packet;
mod request;
mod server;
mod settings;
mod shared;

use std::cell::RefCell;
use std::io;
use std::net::SocketAddr;
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use crate::controller::State;
use crate::event::PadId;
use crate::gamepad::Gamepad;
use crate::players::NewPad;
use desk::Desk;
use server::Server;
pub use settings::{Port, Settings};
use shared::Shared;

/// How many players the protocol has room for.
const SLOTS: usize = 4;

/// A message for a program.
type Letter = (SocketAddr, Vec<u8>);

/// Copies are the same one.
#[derive(Clone, Default)]
pub struct Cemuhook {
    desk: Arc<Mutex<Desk>>,
    server: Rc<RefCell<Option<Server>>>,
}

impl Cemuhook {
    /// Opens, moves or closes the port. If it cannot open it, trying again later with
    /// the same settings may work.
    pub fn configure(&self, settings: Settings) -> io::Result<()> {
        let mut server = self.server.borrow_mut();
        let port = settings.enabled.then(|| settings.port.get());
        if server.as_ref().map(Server::port) == port {
            return Ok(());
        }
        // The old one closes first.
        *server = None;
        lock(&self.desk).forget_clients();
        if let Some(port) = port {
            *server = Some(Server::open(port, self.desk.clone())?);
        }
        Ok(())
    }

    /// Makes emulators see what a gamepad does, for as long as it exists.
    pub fn share<G: Gamepad>(&self, gamepad: G, new: NewPad) -> Shared<G> {
        lock(&self.desk).arrive(new.player, new.id);
        Shared::new(gamepad, new.id, self.clone())
    }

    fn moved(&self, pad: PadId, state: &State) {
        let letters = lock(&self.desk).moved(pad, state, Instant::now());
        self.send(&letters);
    }

    fn left(&self, pad: PadId) {
        let letters = lock(&self.desk).leave(pad, Instant::now());
        self.send(&letters);
    }

    fn send(&self, letters: &[Letter]) {
        if let Some(server) = &*self.server.borrow() {
            server.send(letters);
        }
    }
}

fn lock(desk: &Mutex<Desk>) -> MutexGuard<'_, Desk> {
    // At worst one message is missing, so a panic elsewhere is no harm.
    desk.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
#[path = "../tests/cemuhook.rs"]
mod tests;
