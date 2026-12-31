//! The port where programs of this computer ask.

use std::io;
use std::net::{Ipv4Addr, UdpSocket};
use std::os::fd::AsFd;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use super::desk::Desk;
use super::{Letter, lock};
use crate::watch::{Owner, Wake, Watch};

/// More than any request. The rest of a longer message is lost, and so is the message.
const LONGEST: usize = 128;

/// An open port. Dropping it closes it.
pub struct Server {
    socket: Arc<UdpSocket>,
    port: u16,
    owner: Option<Owner>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    /// Nobody outside of this computer can reach it.
    pub fn open(port: u16, desk: Arc<Mutex<Desk>>) -> io::Result<Self> {
        let socket = Arc::new(UdpSocket::bind((Ipv4Addr::LOCALHOST, port))?);
        // Controllers never wait for a program.
        socket.set_nonblocking(true)?;
        let (owner, watch) = Watch::new(socket.as_fd().try_clone_to_owned()?)?;
        let thread = thread::spawn({
            let socket = socket.clone();
            // Fails only if the system does, and then programs just get no answers.
            move || drop(serve(&socket, &watch, &desk))
        });
        Ok(Self {
            socket,
            port,
            owner: Some(owner),
            thread: Some(thread),
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn send(&self, letters: &[Letter]) {
        for (address, message) in letters {
            // A program that left stops asking, and is soon forgotten.
            let _ = self.socket.send_to(message, address);
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // The port is free only when the thread ends, and it may be needed again.
        self.owner = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn serve(socket: &UdpSocket, watch: &Watch, desk: &Mutex<Desk>) -> io::Result<()> {
    let mut message = [0; LONGEST];
    while let Wake::Ready = watch.wait(None)? {
        let Ok((size, from)) = socket.recv_from(&mut message) else {
            continue;
        };
        if !from.ip().is_loopback() {
            continue;
        }
        let replies = lock(desk).answer(&message[..size], from, Instant::now());
        for reply in replies {
            let _ = socket.send_to(&reply, from);
        }
    }
    Ok(())
}
