//! Opens the configuration file in the editor of the desktop.

use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::{io, thread};

use padguin::config;

use crate::worker::Task;

/// The first one also knows how to open a terminal for the editors that need it.
const OPENERS: [&[&str]; 2] = [&["gio", "open"], &["xdg-open"]];

/// Some of them wait until the editor closes, so nobody waits for them.
pub fn open(tasks: Sender<Task>) {
    thread::spawn(move || {
        if let Err(e) = try_open() {
            let file = config::shown_path();
            // Fails only if the program is ending.
            let _ = tasks.send(Task::Complain(format!("cannot open {file}: {e}")));
        }
    });
}

fn try_open() -> io::Result<()> {
    let path = config::path()?;
    config::create(&path)?;
    let opens = |words: &[&str]| {
        let mut command = Command::new(words[0]);
        let command = command.args(&words[1..]).arg(&path);
        let quiet = command.stdout(Stdio::null()).stderr(Stdio::null());
        quiet.status().is_ok_and(|status| status.success())
    };
    if OPENERS.into_iter().any(opens) {
        return Ok(());
    }
    Err(io::Error::other("no program for text files was found"))
}
