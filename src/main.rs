#![deny(unsafe_code)]

use std::process::ExitCode;
use std::time::Duration;

use padguin::commands;
use padguin::request::Request;

const USAGE: &str = "\
Usage: padguin [COMMAND]

Without a command, opens a screen in the terminal to see and change everything.

  window                Open the window instead
  start                 Use controllers as gamepads, in the background
  stop                  Disconnect every controller and stop
  autostart on|off      Choose whether it starts when you log in
  status                Show who is playing
  pair                  Pair a controller, so any button connects it
  split [PLAYER]        Use the Joy-Con of a pair as two gamepads
  join [PLAYER PLAYER]  Use two Joy-Con as one gamepad
  move PLAYER NUMBER    Give a player the number of another one
  mode MODE [PLAYER]    Choose what games see: ps5, ps5haptics, ps4, xbox,
                        xboxone, switch or switch2
  find PLAYER [PERCENT] Make its controllers vibrate, to know which they are
  disconnect PLAYER     Turn its controllers off
  vibration PERCENT     Choose how strong controllers vibrate
  cemuhook on|off       Choose whether emulators can read motion
  set [--game GAME] [NAME [VALUE]]
                        Show or change any setting, also for one game. Names are
                        those of the configuration file, such as buttons.GL.
                        The value `default` undoes it
  config                Open the configuration file in your editor
  run                   Like start, but in this terminal
  probe [SECONDS]       Show what a controller sends and measure its pace
  version               Show which version this is
  help                  Show this

Without players, split, join and mode apply to everyone from now on.
Without a value, mode, vibration, cemuhook and autostart say the one in use.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        [] => commands::screen::run(),
        ["help" | "--help" | "-h"] => {
            println!("{USAGE}");
            Ok(())
        }
        ["version" | "--version" | "-V"] => {
            println!("padguin {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        ["window"] => commands::window::run(),
        ["start"] => commands::service::start(),
        ["stop"] => commands::service::stop(),
        ["autostart"] => commands::show::autostart(),
        ["autostart", "on"] => commands::service::autostart(true),
        ["autostart", "off"] => commands::service::autostart(false),
        ["run"] => commands::run::run().map(|never| match never {}),
        ["pair"] => commands::pair::run(),
        ["probe"] => commands::probe::run(Duration::from_secs(20)),
        ["probe", seconds] => match seconds.parse() {
            Ok(seconds @ 1..=3600) => commands::probe::run(Duration::from_secs(seconds)),
            _ => return usage(),
        },
        ["config"] => commands::config::run(),
        ["mode"] => commands::show::mode(),
        ["vibration"] => commands::show::vibration(),
        ["cemuhook"] => commands::show::cemuhook(),
        ["set", ref rest @ ..] => match commands::set::Set::parse(rest) {
            Some(set) => set.run(),
            None => return usage(),
        },
        [
            "status" | "join" | "split" | "move" | "mode" | "vibration" | "cemuhook" | "find"
            | "disconnect",
            ..,
        ] => match Request::parse(&args) {
            Some(request) => commands::ask::run(&request),
            None => return usage(),
        },
        _ => return usage(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

#[cfg(test)]
#[path = "../tests/main.rs"]
mod tests;
