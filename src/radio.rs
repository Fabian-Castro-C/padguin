//! Finds controllers, connects them and reads each one in its own thread.

mod shaker;

use std::error::Error;
use std::io;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::bluetooth::l2cap::Address;
use crate::bluetooth::scan::{self, Found};
use crate::controller::{Controller, State};
use crate::event::{Event, Id, Order};
use crate::pace::{Meter, Pace};
use shaker::Shaker;

const MEASURED_REPORTS: usize = 100;
const SLOW_HZ: f64 = 100.0;
const POWER_EVERY: Duration = Duration::from_secs(5 * 60);
/// How long a controller that was let go is ignored. It may call again right away,
/// but nobody presses a button that soon after turning it off.
const REST: Duration = Duration::from_secs(8);
const RETRY_AFTER: Duration = Duration::from_secs(3);
/// How long the scan must hold to say that the adapter works again.
const RECOVERED_AFTER: Duration = Duration::from_secs(1);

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
        let radio = Radio {
            events,
            readers: Vec::new(),
            last_id: 0,
        };
        // Fails only if the program is ending.
        let _ = radio.run();
    });
}

struct Radio {
    events: Sender<Event>,
    readers: Vec<Reader>,
    last_id: Id,
}

impl Radio {
    /// Keeps trying while the adapter is off or missing.
    fn run(mut self) -> Result<(), Box<dyn Error>> {
        let mut has_failed = false;
        loop {
            let is_new = |address| !self.readers.iter().any(|r| r.serves(address));
            let timeout = has_failed.then_some(RECOVERED_AFTER);
            let found = match scan::find(timeout, |f| f.wants_us() && is_new(f.address)) {
                Ok(found) => found,
                Err(e) => {
                    has_failed = true;
                    self.events.send(Event::RadioFailed(e.to_string()))?;
                    thread::sleep(RETRY_AFTER);
                    continue;
                }
            };
            if has_failed {
                has_failed = false;
                self.events.send(Event::RadioRecovered)?;
            }
            if let Some(found) = found {
                self.welcome(&found)?;
            }
        }
    }

    fn welcome(&mut self, found: &Found) -> Result<(), Box<dyn Error>> {
        let model = found.advertisement.model;
        let controller = match Controller::connect(found) {
            Ok(controller) => controller,
            Err(e) => {
                let reason = e.to_string();
                self.events.send(Event::CouldNotConnect { model, reason })?;
                return Ok(());
            }
        };
        self.last_id += 1;
        let id = self.last_id;
        let (orders, inbox) = channel();
        self.events.send(Event::Connected {
            id,
            model,
            paired: !found.advertisement.is_pairing(),
            orders,
        })?;
        let events = self.events.clone();
        self.readers.retain(|r| !r.thread.is_finished());
        self.readers.push(Reader {
            address: found.address,
            thread: thread::spawn(move || serve(id, controller, &inbox, &events)),
        });
        Ok(())
    }
}

/// Serves a controller until either side hangs up.
fn serve(id: Id, mut controller: Controller, inbox: &Receiver<Order>, events: &Sender<Event>) {
    let result = read(id, &mut controller, inbox, events);
    drop(controller);
    let was_let_go = result.is_ok();
    let reason = match result {
        Ok(()) => "no longer needed".to_string(),
        Err(e) => e.to_string(),
    };
    // Fails only if the program is ending.
    let _ = events.send(Event::Disconnected { id, reason });
    if was_let_go {
        // The scan ignores a controller while its thread lives.
        thread::sleep(REST);
    }
}

fn read(
    id: Id,
    controller: &mut Controller,
    inbox: &Receiver<Order>,
    events: &Sender<Event>,
) -> io::Result<()> {
    // The main loop outlives this thread, so nobody misses a failed send.
    let tell = |event| drop(events.send(event));
    let mut power_due = Instant::now();
    let mut state = State::default();
    let mut last = controller.next_sample()?.at;
    let mut gaps = Vec::with_capacity(MEASURED_REPORTS);
    let mut meter = Meter::default();
    let mut shaker = Shaker::default();
    loop {
        if state.is_idle() && Instant::now() >= power_due {
            power_due = Instant::now() + POWER_EVERY;
            if let Some(power) = controller.power()? {
                tell(Event::Powered { id, power });
            }
            last = Instant::now();
        }
        loop {
            match inbox.try_recv() {
                Ok(Order::ShowPlayer(number)) => controller.show_player(number)?,
                Ok(Order::Vibrate(vibration)) => shaker.wanted = vibration,
                Ok(Order::Shake(vibration)) => shaker.shake(vibration, Instant::now()),
                Ok(Order::Pair) => {
                    controller.pair()?;
                    tell(Event::Paired { id });
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        }
        controller.set_vibration(shaker.now(Instant::now()));
        controller.vibrate()?;
        let sample = controller.next_sample()?;
        if sample.state != state {
            state = sample.state;
            tell(Event::Moved { id, state });
        }
        if let Some(hz) = meter.count(sample.at) {
            tell(Event::Paced { id, hz });
        }
        if gaps.len() < MEASURED_REPORTS {
            gaps.push(sample.at - last);
            last = sample.at;
            if gaps.len() == MEASURED_REPORTS
                && let Some(Pace { hz, .. }) = Pace::of(gaps.clone())
                && hz < SLOW_HZ
            {
                tell(Event::Slow { id, hz });
            }
        }
    }
}
