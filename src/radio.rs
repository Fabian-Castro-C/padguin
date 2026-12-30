//! Finds controllers, connects them and reads each one in its own thread.

use std::convert::Infallible;
use std::io;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::{self, JoinHandle};

use crate::bluetooth::l2cap::Address;
use crate::bluetooth::scan;
use crate::controller::{Controller, State};
use crate::event::{Event, Id, Order};
use crate::pace::Pace;

const MEASURED_REPORTS: usize = 100;
const SLOW_HZ: f64 = 100.0;

struct Reader {
    address: Address,
    thread: JoinHandle<()>,
}

impl Reader {
    fn serves(&self, address: Address) -> bool {
        self.address == address && !self.thread.is_finished()
    }
}

pub fn start(events: Sender<Event>) {
    thread::spawn(move || {
        let Err(e) = search(&events);
        let _ = events.send(Event::RadioFailed(e.to_string()));
    });
}

fn search(events: &Sender<Event>) -> Result<Infallible, Box<dyn std::error::Error>> {
    let mut readers: Vec<Reader> = Vec::new();
    let mut id = 0;
    loop {
        let is_new = |address| !readers.iter().any(|r| r.serves(address));
        let Some(found) = scan::find(None, |f| f.wants_us() && is_new(f.address))? else {
            continue;
        };
        let model = found.advertisement.model;
        match Controller::connect(&found) {
            Ok(controller) => {
                id += 1;
                let (orders, inbox) = channel();
                events.send(Event::Connected { id, model, orders })?;
                let events = events.clone();
                readers.retain(|r| !r.thread.is_finished());
                readers.push(Reader {
                    address: found.address,
                    thread: thread::spawn(move || serve(id, controller, &inbox, &events)),
                });
            }
            Err(e) => {
                let reason = e.to_string();
                events.send(Event::CouldNotConnect { model, reason })?;
            }
        }
    }
}

/// Serves a controller until either side hangs up.
fn serve(id: Id, mut controller: Controller, inbox: &Receiver<Order>, events: &Sender<Event>) {
    let reason = match read(id, &mut controller, inbox, events) {
        Ok(()) => "no longer needed".to_string(),
        Err(e) => e.to_string(),
    };
    // Fails only if the program is ending.
    let _ = events.send(Event::Disconnected { id, reason });
}

fn read(
    id: Id,
    controller: &mut Controller,
    inbox: &Receiver<Order>,
    events: &Sender<Event>,
) -> io::Result<()> {
    let mut state = State::default();
    let mut last = controller.next_sample()?.at;
    let mut gaps = Vec::with_capacity(MEASURED_REPORTS);
    loop {
        loop {
            match inbox.try_recv() {
                Ok(Order::ShowPlayer(number)) => controller.show_player(number)?,
                Ok(Order::Rumble(rumble)) => controller.set_rumble(rumble),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        }
        controller.vibrate()?;
        let sample = controller.next_sample()?;
        if sample.state != state {
            state = sample.state;
            if events.send(Event::Moved { id, state }).is_err() {
                return Ok(());
            }
        }
        if gaps.len() < MEASURED_REPORTS {
            gaps.push(sample.at - last);
            last = sample.at;
            if gaps.len() == MEASURED_REPORTS
                && let Some(Pace { hz, .. }) = Pace::of(gaps.clone())
                && hz < SLOW_HZ
            {
                let _ = events.send(Event::Slow { id, hz });
            }
        }
    }
}
