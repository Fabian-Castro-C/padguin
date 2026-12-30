#![deny(unsafe_code)]

mod bluetooth;
mod commands;
mod controller;
mod gamepad;
mod pace;
mod protocol;

use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str = "\
Usage: sw2pad <COMMAND>

  run              Use controllers as Xbox 360 gamepads
  pair             Pair a controller, so any button connects it
  probe [SECONDS]  Show what a controller sends and measure its pace";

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
