//! Lets other `padguin` commands talk to the one that is running.
//!
//! A request is one line over a Unix socket that only this user can reach. The
//! answer is `ok` and the new status, or `error` and a message.

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::Duration;

use crate::event::Event;
use crate::request::Request;
use crate::status::Status;

const TIMEOUT: Duration = Duration::from_secs(3);
const MAX_REQUEST: u64 = 64;

/// Starts to accept requests. Fails if Padguin is already running.
pub fn listen(events: Sender<Event>) -> io::Result<()> {
    listen_at(&path()?, events)
}

pub fn is_running() -> bool {
    path().is_ok_and(|p| UnixStream::connect(p).is_ok())
}

/// Sends a request to the running Padguin and returns the status after it.
pub fn send(request: &Request) -> io::Result<Status> {
    send_to(&path()?, request)
}

fn path() -> io::Result<PathBuf> {
    let folder = env::var_os("XDG_RUNTIME_DIR")
        .ok_or_else(|| io::Error::other("$XDG_RUNTIME_DIR is not set"))?;
    Ok(PathBuf::from(folder).join("padguin.sock"))
}

fn listen_at(path: &Path, events: Sender<Event>) -> io::Result<()> {
    if UnixStream::connect(path).is_ok() {
        return Err(io::Error::other("Padguin is already running"));
    }
    // Nobody answers, so any socket there is left over from an earlier run.
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let listener = UnixListener::bind(path)?;
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            // A client that goes away early only hurts itself.
            let _ = answer(stream, &events);
        }
    });
    Ok(())
}

fn answer(mut stream: UnixStream, events: &Sender<Event>) -> io::Result<()> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    let mut line = String::new();
    BufReader::new((&stream).take(MAX_REQUEST)).read_line(&mut line)?;
    let words: Vec<&str> = line.split_whitespace().collect();
    let result = match Request::parse(&words) {
        Some(request) => {
            let (reply, answer) = channel();
            let _ = events.send(Event::Requested { request, reply });
            answer
                .recv_timeout(TIMEOUT)
                .unwrap_or_else(|_| Err("Padguin did not answer".into()))
        }
        None => Err("unknown request".into()),
    };
    match result {
        Ok(status) => write!(stream, "ok\n{}", status.encode()),
        Err(message) => write!(stream, "error\n{message}"),
    }
}

fn send_to(path: &Path, request: &Request) -> io::Result<Status> {
    let mut stream = UnixStream::connect(path)
        .map_err(|_| io::Error::other("Padguin is not running. Start it with `padguin start`"))?;
    stream.set_read_timeout(Some(2 * TIMEOUT))?;
    stream.write_all(format!("{}\n", request.encode()).as_bytes())?;
    let mut answer = String::new();
    stream.read_to_string(&mut answer)?;
    let strange = || io::Error::other("Padguin gave an unexpected answer. Is it another version?");
    match answer.split_once('\n') {
        Some(("ok", status)) => Status::parse(status).ok_or_else(strange),
        Some(("error", message)) => Err(io::Error::other(message.to_string())),
        _ => Err(strange()),
    }
}

#[cfg(test)]
#[path = "../tests/control.rs"]
mod tests;
