//! `sw2pad probe`: show what a controller sends and how regularly.

use std::time::{Duration, Instant};

use super::{Result, wait_for_sync};
use crate::controller::Controller;
use crate::pace::Pace;
use crate::protocol::buttons::Buttons;

pub fn run(duration: Duration) -> Result<()> {
    let found = wait_for_sync()?;
    let started = Instant::now();
    let mut controller = Controller::connect(&found)?;
    println!("Connected in {} ms.", started.elapsed().as_millis());
    println!("Press buttons for {} seconds.\n", duration.as_secs());

    let first = controller.next_sample()?;
    let mut last = first;
    let mut buttons = Buttons::default();
    let mut gaps = Vec::new();
    while first.at.elapsed() < duration {
        let sample = controller.next_sample()?;
        gaps.push(sample.at - last.at);
        if sample.state.buttons != buttons {
            buttons = sample.state.buttons;
            print_buttons(buttons);
        }
        last = sample;
    }

    let sent = last.counter.wrapping_sub(first.counter);
    let lost = i64::from(sent) - gaps.len() as i64;
    let (left, right) = (last.state.left_stick, last.state.right_stick);
    println!(
        "\nSticks: L({:.2}, {:.2}) R({:.2}, {:.2})",
        left.x, left.y, right.x, right.y
    );
    if let Some(pace) = Pace::of(gaps) {
        println!("{pace} | lost {lost} of {sent}");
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
