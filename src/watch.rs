//! Lets a thread wait for a device and still end when nobody needs it.

use std::io;
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};

pub enum Wake {
    Ready,
    Deadline,
    OwnerGone,
}

/// Dropping it tells the thread to end.
pub struct Owner {
    _stream: UnixStream,
}

pub struct Watch {
    device: OwnedFd,
    owner: UnixStream,
}

impl Watch {
    pub fn new(device: OwnedFd) -> io::Result<(Owner, Self)> {
        let (stream, owner) = UnixStream::pair()?;
        Ok((Owner { _stream: stream }, Self { device, owner }))
    }

    /// Waits until the device has something to read, or until `deadline`.
    pub fn wait(&self, deadline: Option<Instant>) -> io::Result<Wake> {
        let timeout = deadline.map_or(PollTimeout::NONE, |at| {
            let left = at.saturating_duration_since(Instant::now());
            // Rounds up, so that the deadline has passed when this returns.
            let left = left + Duration::from_millis(1);
            PollTimeout::try_from(left).unwrap_or(PollTimeout::MAX)
        });
        let mut fds = [
            PollFd::new(self.device.as_fd(), PollFlags::POLLIN),
            PollFd::new(self.owner.as_fd(), PollFlags::POLLIN),
        ];
        poll(&mut fds, timeout)?;
        let [device, owner] = fds.map(|fd| fd.any().unwrap_or(true));
        Ok(match (owner, device) {
            (true, _) => Wake::OwnerGone,
            (_, true) => Wake::Ready,
            _ => Wake::Deadline,
        })
    }
}
