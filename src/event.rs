//! What the threads of `padguin run` tell each other.

use std::sync::mpsc::Sender;

use crate::controller::State;
use crate::profile::Profile;
use crate::protocol::advertisement::Model;
use crate::protocol::power::Power;
use crate::protocol::vibration::Vibration;
use crate::request::Request;
use crate::status::Status;

/// Identifies a connection. Never reused, not even by the same controller.
pub type Id = u32;

/// Identifies a virtual gamepad. Never reused either.
pub type PadId = u32;

/// Sent to the main loop.
pub enum Event {
    Connected {
        id: Id,
        model: Model,
        paired: bool,
        orders: Sender<Order>,
    },
    Moved {
        id: Id,
        state: State,
    },
    Powered {
        id: Id,
        power: Power,
    },
    /// From now on, any button connects it.
    Paired {
        id: Id,
    },
    Slow {
        id: Id,
        hz: f64,
    },
    /// How many readings per second arrive, whenever that changes.
    Paced {
        id: Id,
        hz: u16,
    },
    Disconnected {
        id: Id,
        reason: String,
    },
    CouldNotConnect {
        model: Model,
        reason: String,
    },
    /// A game changed the vibration of a gamepad.
    Vibrated {
        pad: PadId,
        vibration: Vibration,
    },
    /// The configuration changed, or a game started or ended.
    Configured {
        profile: Profile,
        /// Why the latest configuration is not in use, if so.
        problem: Option<String>,
    },
    /// No controller can connect for now.
    RadioFailed(String),
    RadioRecovered,
    Requested {
        request: Request,
        reply: Sender<Result<Status, String>>,
    },
}

/// Sent to the thread that serves a controller. Hanging up disconnects it.
#[derive(Debug, PartialEq, Eq)]
pub enum Order {
    ShowPlayer(usize),
    Vibrate(Vibration),
    /// Vibrates like this for a moment, whatever the game wants.
    Shake(Vibration),
    Pair,
}
