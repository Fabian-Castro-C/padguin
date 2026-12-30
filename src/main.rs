#![deny(unsafe_code)]

mod att;
mod controller;
mod l2cap;
mod pace;
mod probe;
mod protocol;
mod scan;

use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str = "Usage: sw2pad probe [SECONDS]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let seconds = match args[..] {
        ["probe"] => Some(20),
        ["probe", seconds] => seconds.parse().ok().filter(|s| (1..=3600).contains(s)),
        _ => None,
    };
    let Some(seconds) = seconds else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match probe::run(Duration::from_secs(seconds)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}
