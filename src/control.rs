//! Lets other `sw2pad` commands talk to the one that is running.
//!
//! A request is one line over a Unix socket that only this user can reach. The
//! answer is `ok` or `error` on its own line, then a message.

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::Duration;

use crate::event::Event;

const TIMEOUT: Duration = Duration::from_secs(3);
const MAX_REQUEST: u64 = 64;

/// Player numbers start at 1. Without them, a request applies to everyone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Join(Option<(usize, usize)>),
    Split(Option<usize>),
}

impl Request {
    pub fn parse(words: &[&str]) -> Option<Self> {
        match words {
            ["join"] => Some(Self::Join(None)),
            ["join", a, b] => Some(Self::Join(Some((a.parse().ok()?, b.parse().ok()?)))),
            ["split"] => Some(Self::Split(None)),
            ["split", player] => Some(Self::Split(Some(player.parse().ok()?))),
            _ => None,
        }
    }

    fn encode(&self) -> String {
        match self {
            Self::Join(None) => "join\n".into(),
            Self::Join(Some((a, b))) => format!("join {a} {b}\n"),
            Self::Split(None) => "split\n".into(),
            Self::Split(Some(player)) => format!("split {player}\n"),
        }
    }
}

/// Starts to accept requests. Fails if sw2pad is already running.
pub fn listen(events: Sender<Event>) -> io::Result<()> {
    listen_at(&path()?, events)
}

/// Sends a request to the running sw2pad and returns its answer.
pub fn send(request: &Request) -> io::Result<String> {
    send_to(&path()?, request)
}

fn path() -> io::Result<PathBuf> {
    let folder = env::var_os("XDG_RUNTIME_DIR")
        .ok_or_else(|| io::Error::other("$XDG_RUNTIME_DIR is not set"))?;
    Ok(PathBuf::from(folder).join("sw2pad.sock"))
}

fn listen_at(path: &Path, events: Sender<Event>) -> io::Result<()> {
    if UnixStream::connect(path).is_ok() {
        return Err(io::Error::other("sw2pad is already running"));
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
                .unwrap_or_else(|_| Err("sw2pad did not answer".into()))
        }
        None => Err("unknown request".into()),
    };
    match result {
        Ok(message) => write!(stream, "ok\n{message}"),
        Err(message) => write!(stream, "error\n{message}"),
    }
}

fn send_to(path: &Path, request: &Request) -> io::Result<String> {
    let mut stream = UnixStream::connect(path)
        .map_err(|_| io::Error::other("sw2pad is not running. Start it with `sw2pad run`"))?;
    stream.set_read_timeout(Some(2 * TIMEOUT))?;
    stream.write_all(request.encode().as_bytes())?;
    let mut answer = String::new();
    stream.read_to_string(&mut answer)?;
    match answer.split_once('\n') {
        Some(("ok", message)) => Ok(message.to_string()),
        Some(("error", message)) => Err(io::Error::other(message.to_string())),
        _ => Err(io::Error::other("sw2pad gave an unexpected answer")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_survive_the_trip() {
        for request in [
            Request::Join(None),
            Request::Join(Some((1, 2))),
            Request::Split(None),
            Request::Split(Some(3)),
        ] {
            let line = request.encode();
            let words: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(Request::parse(&words), Some(request));
        }
        for bad in [&["join", "1"][..], &["split", "x"], &["split", "-1"], &[]] {
            assert_eq!(Request::parse(bad), None);
        }
    }

    #[test]
    fn answers_requests_and_allows_only_one_listener() {
        let path = env::temp_dir().join(format!("sw2pad-test-{}.sock", std::process::id()));
        let (sender, events) = channel();
        // A leftover socket must not get in the way.
        drop(UnixListener::bind(&path).unwrap());
        listen_at(&path, sender.clone()).unwrap();
        assert!(listen_at(&path, sender).is_err());

        thread::spawn(move || {
            for event in events {
                let Event::Requested { request, reply } = event else {
                    continue;
                };
                let _ = reply.send(match request {
                    Request::Split(_) => Ok("Player 1\nPlayer 2".into()),
                    Request::Join(_) => Err("no such player".into()),
                });
            }
        });
        let split = send_to(&path, &Request::Split(None)).unwrap();
        assert_eq!(split, "Player 1\nPlayer 2");
        let join = send_to(&path, &Request::Join(Some((8, 9)))).unwrap_err();
        assert_eq!(join.to_string(), "no such player");
        fs::remove_file(&path).unwrap();
    }
}
