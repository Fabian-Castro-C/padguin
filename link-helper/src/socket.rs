//! A raw HCI socket. All `unsafe` code of the helper lives here.
#![allow(unsafe_code)]

use std::io;
use std::mem::size_of;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::time::Instant;

const BTPROTO_HCI: libc::c_int = 1;
const HCI_CHANNEL_RAW: u16 = 0;
const SOL_HCI: libc::c_int = 0;
const HCI_FILTER: libc::c_int = 2;

const EVENT_PACKETS: u32 = 1 << 4;
/// Bits for the events that `event.rs` understands: 0x0F and 0x3E.
const EVENTS: [u32; 2] = [1 << 0x0F, 1 << (0x3E - 32)];

/// `struct sockaddr_hci` from the kernel's `hci_sock.h`.
#[repr(C)]
struct SockaddrHci {
    family: libc::sa_family_t,
    device: u16,
    channel: u16,
}

/// `struct hci_ufilter` from the kernel's `hci_sock.h`.
#[repr(C)]
struct Filter {
    packets: u32,
    events: [u32; 2],
    opcode: u16,
}

pub struct Socket(OwnedFd);

impl Socket {
    pub fn open(index: u16) -> io::Result<Self> {
        let kind = libc::SOCK_RAW | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK;
        // SAFETY: plain syscall; the result is checked before use.
        let fd = check(unsafe { libc::socket(libc::AF_BLUETOOTH, kind, BTPROTO_HCI) })?;
        // SAFETY: `fd` was just created and nothing else owns it.
        let socket = Self(unsafe { OwnedFd::from_raw_fd(fd) });

        let filter = Filter {
            packets: EVENT_PACKETS,
            events: EVENTS,
            opcode: 0,
        };
        // SAFETY: the pointer and length describe `filter`.
        check(unsafe {
            libc::setsockopt(
                fd,
                SOL_HCI,
                HCI_FILTER,
                (&raw const filter).cast(),
                size_of::<Filter>() as libc::socklen_t,
            )
        })?;

        let address = SockaddrHci {
            family: libc::AF_BLUETOOTH as libc::sa_family_t,
            device: index,
            channel: HCI_CHANNEL_RAW,
        };
        let len = size_of::<SockaddrHci>() as libc::socklen_t;
        // SAFETY: `address` is a valid sockaddr_hci of `len` bytes.
        check(unsafe { libc::bind(fd, (&raw const address).cast(), len) })?;
        Ok(socket)
    }

    pub fn send(&self, packet: &[u8]) -> io::Result<()> {
        // SAFETY: the pointer and length describe `packet`.
        let sent = unsafe { libc::write(self.0.as_raw_fd(), packet.as_ptr().cast(), packet.len()) };
        if sent < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// Receives one packet, or fails with `TimedOut` once `deadline` passes.
    pub fn recv(&self, buf: &mut [u8], deadline: Instant) -> io::Result<usize> {
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let millis = left.as_micros().div_ceil(1000) as libc::c_int;
            let mut fd = libc::pollfd {
                fd: self.0.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: `fd` is one valid pollfd.
            if check(unsafe { libc::poll(&raw mut fd, 1, millis) })? == 0 {
                return Err(io::ErrorKind::TimedOut.into());
            }
            // SAFETY: the pointer and length describe `buf`, borrowed exclusively.
            let n = unsafe { libc::read(self.0.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) };
            if n >= 0 {
                return Ok(n as usize);
            }
            let e = io::Error::last_os_error();
            if e.kind() != io::ErrorKind::WouldBlock {
                return Err(e);
            }
        }
    }
}

fn check(result: libc::c_int) -> io::Result<libc::c_int> {
    if result < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_kernel_struct_sizes() {
        assert_eq!(size_of::<SockaddrHci>(), 6);
        assert_eq!(size_of::<Filter>(), 16);
    }
}
