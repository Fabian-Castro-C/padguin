//! Talks to the running Padguin and to its configuration, so that the window never waits.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use std::{io, mem};

use padguin::commands;
use padguin::config::{self, Change, Choices, Key};
use padguin::protocol::advertisement::Model;
use padguin::request::Request;
use padguin::status::{Player, Status};
use padguin::{control, service, settings};
use slint::{EventLoopError, Weak};

use crate::show;
use crate::ui::App;

/// Often enough to see buttons light up as they are pressed.
const LOOK_EVERY: Duration = Duration::from_millis(30);
/// While Padguin is stopped.
const KNOCK_EVERY: Duration = Duration::from_millis(500);
const READ_EVERY: Duration = Duration::from_millis(700);

/// Something that the user wants.
#[derive(Debug, Clone, PartialEq)]
pub enum Task {
    Ask(Request),
    /// Joins this player with another one that fits.
    Join(usize),
    /// Changes the settings that are open.
    Change(Change),
    /// Gives these back to what they usually are.
    Forget(Vec<Key>),
    /// Forgets everything that the open game has of its own.
    ForgetGame,
    /// Opens the settings of a game, or those for every game.
    Open(Option<String>),
    Start,
    Stop,
    Autostart(bool),
    Complain(String),
    ForgetProblem,
}

/// Everything the window shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Seen {
    pub running: bool,
    pub autostart: bool,
    pub status: Status,
    pub choices: Choices,
    /// Whose settings are open.
    pub game: Option<String>,
    /// Those that can have settings: from the file, the running one and the open one.
    pub games: Vec<String>,
    pub problem: String,
}

pub fn start(app: Weak<App>) -> Sender<Task> {
    let (sender, tasks) = channel();
    thread::spawn(move || Worker::new().run(&tasks, &app));
    sender
}

/// The latest that the window has to show. It may not look for hours while it is
/// hidden, and older news are of no use then.
#[derive(Clone, Default)]
struct News(Arc<Mutex<Option<Seen>>>);

impl News {
    /// Fails if the window is gone.
    fn put(&self, seen: Seen, app: &Weak<App>) -> Result<(), EventLoopError> {
        let is_waiting = self.replace(Some(seen)).is_some();
        if is_waiting {
            return Ok(());
        }
        let news = self.clone();
        app.upgrade_in_event_loop(move |app| {
            if let Some(seen) = news.replace(None) {
                show::show(&app, &seen);
            }
        })
    }

    fn replace(&self, seen: Option<Seen>) -> Option<Seen> {
        let mut latest = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        mem::replace(&mut latest, seen)
    }
}

struct Worker {
    seen: Seen,
    news: News,
    /// What went wrong with the last task.
    complaint: Option<String>,
    /// What the user already read, although it is still going on.
    forgotten: Option<String>,
    config_problem: Option<String>,
    read_due: Instant,
}

impl Worker {
    fn new() -> Self {
        Self {
            seen: Seen {
                autostart: service::has_autostart(),
                ..Seen::default()
            },
            news: News::default(),
            complaint: None,
            forgotten: None,
            config_problem: None,
            read_due: Instant::now(),
        }
    }

    fn run(mut self, tasks: &Receiver<Task>, app: &Weak<App>) {
        let mut shown = None;
        loop {
            self.look();
            if shown.as_ref() != Some(&self.seen) {
                shown = Some(self.seen.clone());
                if self.news.put(self.seen.clone(), app).is_err() {
                    return;
                }
            }
            let pause = if self.seen.running {
                LOOK_EVERY
            } else {
                KNOCK_EVERY
            };
            match tasks.recv_timeout(pause) {
                Ok(task) => {
                    self.complaint = self.carry_out(task).err().map(|e| e.to_string());
                    self.read_due = Instant::now();
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn look(&mut self) {
        let status = control::send(&Request::Status);
        self.seen.running = status.is_ok() || control::is_running();
        self.seen.status = status.unwrap_or_else(|_| remembered());
        if Instant::now() >= self.read_due {
            self.read_due = Instant::now() + READ_EVERY;
            match Choices::read(self.seen.game.as_deref()) {
                Ok(choices) => (self.seen.choices, self.config_problem) = (choices, None),
                Err(problem) => self.config_problem = Some(problem),
            }
        }
        self.seen.games = games(&self.seen);
        self.seen.problem = self.problem();
    }

    fn problem(&mut self) -> String {
        let own = self.complaint.iter().chain(&self.config_problem);
        let problem = own.chain(&self.seen.status.problems).next().cloned();
        if problem.is_none() {
            self.forgotten = None;
        }
        let news = problem.filter(|p| self.forgotten.as_ref() != Some(p));
        news.unwrap_or_default()
    }

    /// Changes the settings that are open.
    fn change(&self, change: &Change) -> io::Result<()> {
        config::change(&config::path()?, self.seen.game.as_deref(), change)
    }

    fn carry_out(&mut self, task: Task) -> io::Result<()> {
        let other = |e: Box<dyn std::error::Error>| io::Error::other(e.to_string());
        match task {
            Task::Ask(request) => control::send(&request).map(|_| ()),
            Task::Join(player) => {
                let partner = partner(&self.seen.status.players, player)
                    .ok_or_else(|| io::Error::other("there is no other Joy-Con to join"))?;
                control::send(&Request::Join(Some((player, partner)))).map(|_| ())
            }
            Task::Change(change) => self.change(&change),
            Task::Forget(keys) => {
                let mut changes = keys.into_iter().map(Change::Forget);
                changes.try_for_each(|change| self.change(&change))
            }
            Task::ForgetGame => {
                self.change(&Change::ForgetGame)?;
                self.seen.game = None;
                Ok(())
            }
            Task::Open(game) => {
                self.seen.game = game;
                Ok(())
            }
            Task::Start => commands::service::launch().map_err(other),
            Task::Stop => commands::service::halt().map_err(other),
            Task::Autostart(on) => {
                service::set_autostart(on)?;
                self.seen.autostart = on;
                Ok(())
            }
            Task::Complain(problem) => Err(io::Error::other(problem)),
            Task::ForgetProblem => {
                self.forgotten = Some(self.seen.problem.clone());
                Ok(())
            }
        }
    }
}

/// What a stopped Padguin will start with.
fn remembered() -> Status {
    Status {
        mode: settings::load(),
        grip: settings::load(),
        ..Status::default()
    }
}

/// The name of the running game, as the settings call it if they have it.
pub fn playing(status: &Status) -> Option<&String> {
    let game = status.game.as_ref()?;
    Some(game.key.as_ref().unwrap_or(&game.label))
}

fn games(seen: &Seen) -> Vec<String> {
    let mut games = seen.choices.games.clone();
    for more in playing(&seen.status).into_iter().chain(&seen.game) {
        if !games.contains(more) {
            games.push(more.clone());
        }
    }
    games
}

/// Another player with the Joy-Con that this one lacks.
pub fn partner(players: &[Player], number: usize) -> Option<usize> {
    let lone = |player: &Player| match player.controllers[..] {
        [only] if !player.joined && only.model.is_joycon() => Some(only.model),
        _ => None,
    };
    let model: Model = players.iter().find(|p| p.number == number).and_then(lone)?;
    let fits = |p: &&Player| lone(p).is_some_and(|other| other != model);
    players.iter().find(fits).map(|p| p.number)
}

#[cfg(test)]
#[path = "../tests/worker.rs"]
mod tests;
