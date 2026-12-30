//! Answers the force feedback requests that games make to a virtual gamepad.
//!
//! A game that uploads an effect is stuck until someone answers, so this runs in
//! its own thread.

use std::io;
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use evdev::uinput::VirtualDevice;
use evdev::{EventSummary, FFEffectCode, InputEvent, UInputCode};
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};

use super::effects::Effects;
use crate::protocol::vibration::Rumble;

/// A virtual device whose force feedback is taken care of.
///
/// Dropping it ends the thread and removes the device.
pub struct Feedback {
    device: Arc<Mutex<VirtualDevice>>,
    /// The thread notices when this end closes.
    _alive: UnixStream,
}

impl Feedback {
    /// Calls `on_rumble` with every change.
    pub fn new(
        device: VirtualDevice,
        on_rumble: impl Fn(Rumble) + Send + 'static,
    ) -> io::Result<Self> {
        let requests = device.as_fd().try_clone_to_owned()?;
        let device = Arc::new(Mutex::new(device));
        let (alive, owner) = UnixStream::pair()?;
        let server = Server {
            device: device.clone(),
            requests,
            owner,
        };
        thread::spawn(move || {
            // Fails only if the device breaks, which sending input reports too.
            let _ = server.run(&on_rumble);
        });
        Ok(Self {
            device,
            _alive: alive,
        })
    }

    pub fn device(&self) -> MutexGuard<'_, VirtualDevice> {
        lock(&self.device)
    }
}

enum Wake {
    Request,
    Deadline,
    OwnerGone,
}

struct Server {
    device: Arc<Mutex<VirtualDevice>>,
    /// The same device, to wait for requests without locking it.
    requests: OwnedFd,
    owner: UnixStream,
}

impl Server {
    fn run(&self, on_rumble: &impl Fn(Rumble)) -> io::Result<()> {
        let mut effects = Effects::new();
        let mut last = Rumble::default();
        loop {
            match self.wait(effects.next_change(Instant::now()))? {
                Wake::Request => self.answer(&mut effects)?,
                Wake::Deadline => {}
                Wake::OwnerGone => return Ok(()),
            }
            let rumble = effects.rumble(Instant::now());
            if rumble != last {
                on_rumble(rumble);
                last = rumble;
            }
        }
    }

    fn wait(&self, deadline: Option<Instant>) -> io::Result<Wake> {
        let timeout = deadline.map_or(PollTimeout::NONE, |at| {
            let left = at.saturating_duration_since(Instant::now());
            // Rounds up, so that the deadline has passed when this returns.
            let left = left + Duration::from_millis(1);
            PollTimeout::try_from(left).unwrap_or(PollTimeout::MAX)
        });
        let mut fds = [
            PollFd::new(self.requests.as_fd(), PollFlags::POLLIN),
            PollFd::new(self.owner.as_fd(), PollFlags::POLLIN),
        ];
        poll(&mut fds, timeout)?;
        let [request, owner] = fds.map(|fd| fd.any().unwrap_or(true));
        Ok(match (owner, request) {
            (true, _) => Wake::OwnerGone,
            (_, true) => Wake::Request,
            _ => Wake::Deadline,
        })
    }

    fn answer(&self, effects: &mut Effects) -> io::Result<()> {
        let mut device = lock(&self.device);
        let events: Vec<InputEvent> = device.fetch_events()?.collect();
        let now = Instant::now();
        for event in events {
            match event.destructure() {
                // Dropping what `process_…` returns unblocks the game.
                EventSummary::UInput(event, UInputCode::UI_FF_UPLOAD, _) => {
                    let upload = device.process_ff_upload(event)?;
                    effects.upload(upload.effect_id() as u16, &upload.effect(), now);
                }
                EventSummary::UInput(event, UInputCode::UI_FF_ERASE, _) => {
                    let erase = device.process_ff_erase(event)?;
                    effects.erase(erase.effect_id() as u16);
                }
                EventSummary::ForceFeedback(_, FFEffectCode::FF_GAIN, gain) => {
                    effects.set_gain(gain.clamp(0, 0xFFFF) as u16);
                }
                EventSummary::ForceFeedback(_, FFEffectCode(id), times) => {
                    effects.play(id, times, now);
                }
                _ => {}
            }
        }
        Ok(())
    }
}

fn lock(device: &Mutex<VirtualDevice>) -> MutexGuard<'_, VirtualDevice> {
    // Sending events leaves nothing half done, so a panic elsewhere is no harm.
    device.lock().unwrap_or_else(PoisonError::into_inner)
}
