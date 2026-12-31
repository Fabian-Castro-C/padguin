#![deny(unsafe_code)]

mod bluetooth;
mod commands;
mod control;
mod controller;
mod event;
mod gamepad;
mod layout;
mod pace;
mod players;
mod protocol;
mod radio;
mod settings;

use std::process::ExitCode;
use std::time::Duration;

use control::Request;

const USAGE: &str = "\
Usage: sw2pad <COMMAND>

  run                   Use controllers as virtual gamepads
  pair                  Pair a controller, so any button connects it
  split [PLAYER]        Use the Joy-Con of a pair as two gamepads
  join [PLAYER PLAYER]  Use two Joy-Con as one gamepad
  mode MODE [PLAYER]    Choose what games see: ps5 (has gyroscope) or xbox
  probe [SECONDS]       Show what a controller sends and measure its pace

Without players, split, join and mode apply to everyone from now on.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["run"] => commands::run::run().map(|never| match never {}),
        ["pair"] => commands::pair::run(),
        ["probe"] => commands::probe::run(Duration::from_secs(20)),
        ["probe", seconds] => match seconds.parse() {
            Ok(seconds @ 1..=3600) => commands::probe::run(Duration::from_secs(seconds)),
            _ => return usage(),
        },
        ["join" | "split" | "mode", ..] => match Request::parse(&args) {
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
