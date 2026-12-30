//! `sw2pad probe`: connect to one controller, show input, measure its pace.

use std::error::Error;
use std::time::{Duration, Instant};

use crate::controller::Controller;
use crate::pace::Pace;
use crate::protocol::Buttons;
use crate::scan;

const SCAN_TIMEOUT: Duration = Duration::from_secs(60);
const SILENCE_TIMEOUT: Duration = Duration::from_secs(5);

pub fn run(duration: Duration) -> Result<(), Box<dyn Error>> {
    println!("Hold Sync on the controller until its lights sweep...");
    let found = scan::find_pairing(SCAN_TIMEOUT)?.ok_or("no controller in pairing mode found")?;
    println!("Found {}. Connecting...", found.advertisement.model.name());

    let started = Instant::now();
    let mut controller = Controller::connect(&found)?;
    println!("Connected in {} ms.", started.elapsed().as_millis());
    println!("Press buttons for {} seconds.\n", duration.as_secs());

    let end = Instant::now() + duration;
    let mut buttons = Buttons::default();
    let mut previous: Option<Instant> = None;
    let mut last = None;
    let mut gaps = Vec::new();
    while Instant::now() < end {
        let (at, report) = controller.next_report(Instant::now() + SILENCE_TIMEOUT)?;
        gaps.extend(previous.replace(at).map(|previous| at - previous));
        if report.buttons != buttons {
            buttons = report.buttons;
            print_buttons(buttons);
        }
        last = Some(report);
    }

    if let Some(report) = last {
        println!(
            "\nSticks (raw): L{:?} R{:?}",
            report.left_stick, report.right_stick
        );
    }
    match Pace::of(gaps) {
        Some(pace) => println!("{pace}"),
        None => println!("Not enough reports to measure."),
    }
    Ok(())
}

fn print_buttons(buttons: Buttons) {
    let names = buttons.names();
    if names.is_empty() {
        println!("(released)");
    } else {
        println!("{}", names.join(" + "));
    }
}
