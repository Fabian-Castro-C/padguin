//! Minimal L2CAP socket on the fixed ATT channel. All `unsafe` code lives here.
#![allow(unsafe_code)]

use std::mem::size_of;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::time::{Duration, Instant};
use std::{fmt, io};

const BTPROTO_L2CAP: libc::c_int = 0;
const SOL_BLUETOOTH: libc::c_int = 274;
const BT_SECURITY: libc::c_int = 4;
const BT_SECURITY_LOW: u8 = 1;
const BT_PHY: libc::c_int = 14;
const BT_PHY_LE_2M_TX: u32 = 1 << 11;
const BT_PHY_LE_2M_RX: u32 = 1 << 12;
const ATT_CID: u16 = 4;

/// A Bluetooth LE address, stored in the usual display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Address {
    pub bytes: [u8; 6],
    pub random: bool,
}

impl Address {
    pub fn parse(text: &str, random: bool) -> Option<Self> {
        let mut bytes = [0; 6];
        let mut parts = text.split(':');
        for byte in &mut bytes {
            *byte = u8::from_str_radix(parts.next()?, 16).ok()?;
        }
        parts.next().is_none().then_some(Self { bytes, random })
    }

    pub fn kind(self) -> &'static str {
        if self.random { "random" } else { "public" }
    }

    fn to_sockaddr(self) -> SockaddrL2 {
        let mut bdaddr = self.bytes;
        bdaddr.reverse();
        SockaddrL2 {
            family: libc::AF_BLUETOOTH as libc::sa_family_t,
            psm: 0,
            bdaddr,
            cid: ATT_CID.to_le(),
            bdaddr_type: if self.random { 2 } else { 1 },
        }
    }
}

/// `struct sockaddr_l2` from the kernel's `l2cap.h`.
#[repr(C)]
struct SockaddrL2 {
    family: libc::sa_family_t,
    psm: u16,
    bdaddr: [u8; 6],
    cid: u16,
    bdaddr_type: u8,
}

pub struct Socket(OwnedFd);

impl Socket {
    pub fn connect(local: Address, remote: Address, timeout: Duration) -> io::Result<Self> {
        let kind = libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK;
        // SAFETY: plain syscall; the result is checked before use.
        let fd = check(unsafe { libc::socket(libc::AF_BLUETOOTH, kind, BTPROTO_L2CAP) })?;
        // SAFETY: `fd` was just created and nothing else owns it.
        let socket = Self(unsafe { OwnedFd::from_raw_fd(fd) });

        // `struct bt_security { level, key_size }`
        socket.set_option(BT_SECURITY, &[BT_SECURITY_LOW, 0])?;

        let len = size_of::<SockaddrL2>() as libc::socklen_t;
        let address = local.to_sockaddr();
        // SAFETY: `address` is a valid sockaddr_l2 of `len` bytes.
        check(unsafe { libc::bind(fd, (&raw const address).cast(), len) })?;

        let address = remote.to_sockaddr();
        // SAFETY: as above.
        if let Err(e) = check(unsafe { libc::connect(fd, (&raw const address).cast(), len) })
            && e.raw_os_error() != Some(libc::EINPROGRESS)
        {
            return Err(e);
        }
        socket.wait(libc::POLLOUT, Instant::now() + timeout)?;
        socket.take_error()?;
        Ok(socket)
    }

    /// Switches the link from 1 to 2 Mbit/s, which leaves room for more links.
    ///
    /// Fails on kernels that cannot do it for a single link.
    pub fn use_2m_phy(&self) -> io::Result<()> {
        self.set_option(BT_PHY, &(BT_PHY_LE_2M_TX | BT_PHY_LE_2M_RX).to_ne_bytes())
    }

    fn set_option(&self, name: libc::c_int, value: &[u8]) -> io::Result<()> {
        // SAFETY: the pointer and length describe `value`.
        check(unsafe {
            libc::setsockopt(
                self.0.as_raw_fd(),
                SOL_BLUETOOTH,
                name,
                value.as_ptr().cast(),
                value.len() as libc::socklen_t,
            )
        })?;
        Ok(())
    }

    pub fn send(&self, data: &[u8]) -> io::Result<()> {
        loop {
            // SAFETY: the pointer and length describe `data`.
            let sent = unsafe {
                libc::send(
                    self.0.as_raw_fd(),
                    data.as_ptr().cast(),
                    data.len(),
                    libc::MSG_NOSIGNAL,
                )
            };
            if sent >= 0 {
                return Ok(());
            }
            let e = io::Error::last_os_error();
            match e.kind() {
                io::ErrorKind::Interrupted => {}
                io::ErrorKind::WouldBlock => {
                    self.wait(libc::POLLOUT, Instant::now() + Duration::from_secs(1))?;
                }
                _ => return Err(e),
            }
        }
    }

    /// Receives one packet, or fails with `TimedOut` once `deadline` passes.
    pub fn recv(&self, buf: &mut [u8], deadline: Instant) -> io::Result<usize> {
        loop {
            self.wait(libc::POLLIN, deadline)?;
            // SAFETY: the pointer and length describe `buf`, borrowed exclusively.
            let n =
                unsafe { libc::recv(self.0.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len(), 0) };
            if n > 0 {
                return Ok(n as usize);
            }
            if n == 0 {
                return Err(io::ErrorKind::ConnectionReset.into());
            }
            let e = io::Error::last_os_error();
            if !matches!(
                e.kind(),
                io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
            ) {
                return Err(e);
            }
        }
    }

    fn wait(&self, events: libc::c_short, deadline: Instant) -> io::Result<()> {
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let millis = left.as_micros().div_ceil(1000).min(i32::MAX as u128) as libc::c_int;
            let mut fd = libc::pollfd {
                fd: self.0.as_raw_fd(),
                events,
                revents: 0,
            };
            // SAFETY: `fd` is one valid pollfd.
            match check(unsafe { libc::poll(&raw mut fd, 1, millis) }) {
                Ok(0) => return Err(io::ErrorKind::TimedOut.into()),
                Ok(_) => return Ok(()),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
    }

    fn take_error(&self) -> io::Result<()> {
        let mut error: libc::c_int = 0;
        let mut len = size_of::<libc::c_int>() as libc::socklen_t;
        // SAFETY: `error` and `len` are valid for writes of the stated size.
        check(unsafe {
            libc::getsockopt(
                self.0.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_ERROR,
                (&raw mut error).cast(),
                &raw mut len,
            )
        })?;
        if error == 0 {
            Ok(())
        } else {
            Err(io::Error::from_raw_os_error(error))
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

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c, d, e, g] = self.bytes;
        write!(f, "{a:02X}:{b:02X}:{c:02X}:{d:02X}:{e:02X}:{g:02X}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_kernel_struct_size() {
        assert_eq!(size_of::<SockaddrL2>(), 14);
    }

    #[test]
    fn parses_addresses() {
        let address = Address::parse("AA:BB:CC:00:11:22", false).unwrap();
        assert_eq!(address.bytes, [0xAA, 0xBB, 0xCC, 0x00, 0x11, 0x22]);
        assert_eq!(address.to_string(), "AA:BB:CC:00:11:22");
        assert_eq!(
            address.to_sockaddr().bdaddr,
            [0x22, 0x11, 0x00, 0xCC, 0xBB, 0xAA]
        );
        assert_eq!(Address::parse("AA:BB", false), None);
        assert_eq!(Address::parse("AA:BB:CC:00:11:22:33", false), None);
    }
}
