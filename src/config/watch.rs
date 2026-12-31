//! Notices when the file changes or a game starts.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use super::{Config, file};
use crate::event::Event;
use crate::games;
use crate::profile::Profile;

const EVERY: Duration = Duration::from_secs(1);

/// Reports how controllers should behave, now and after every change.
pub fn watch(events: Sender<Event>) {
    thread::spawn(move || {
        let path = file::path();
        let mut watcher = Watcher::default();
        let mut last = None;
        loop {
            let news = watcher.look(&path);
            if last.as_ref() != Some(&news) {
                let (profile, problem) = news.clone();
                if events.send(Event::Configured { profile, problem }).is_err() {
                    return;
                }
                last = Some(news);
            }
            thread::sleep(EVERY);
        }
    });
}

#[derive(Default)]
struct Watcher {
    text: String,
    /// The last one without mistakes.
    config: Config,
    problem: Option<String>,
}

impl Watcher {
    fn look(&mut self, path: &std::io::Result<PathBuf>) -> (Profile, Option<String>) {
        let text = match path {
            Ok(path) => file::read(path).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) => Err(e.to_string()),
        };
        match text {
            Ok(text) if text == self.text && self.problem.is_none() => {}
            Ok(text) => self.read(text),
            Err(problem) => self.problem = Some(problem),
        }
        // Without the list, it is as if no game was running.
        let running = games::running().unwrap_or_default();
        (self.config.profile(&running), self.problem.clone())
    }

    fn read(&mut self, text: String) {
        match Config::parse(&text) {
            Ok(config) => (self.config, self.problem) = (config, None),
            Err(problem) => self.problem = Some(problem),
        }
        self.text = text;
    }
}

#[cfg(test)]
#[path = "../../tests/config/watch.rs"]
mod tests;
