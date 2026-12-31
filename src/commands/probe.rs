//! `padguin probe`: show what a controller sends and how regularly.

use std::time::{Duration, Instant};

use super::{Result, wait_for};
use crate::bluetooth::scan::Found;
use crate::control;
use crate::controller::Controller;
use crate::pace::Pace;
use crate::protocol::buttons::Buttons;

pub fn run(duration: Duration) -> Result<()> {
    if control::is_running() {
        return Err("Padguin is running and takes every controller. Stop it first".into());
    }
    println!("Press any button on a paired controller, or hold Sync on another...");
    let found = wait_for(Found::wants_us)?;
    let started = Instant::now();
    let mut controller = Controller::connect(&found)?;
    controller.show_player(1)?;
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

    let (left, right) = (last.state.left_stick, last.state.right_stick);
    println!(
        "\nSticks: L({:.2}, {:.2}) R({:.2}, {:.2})",
        left.x, left.y, right.x, right.y
    );
    let motion = last.state.motion;
    println!("Gyroscope (degrees/s): {:.1?}", motion.gyro);
    println!("Accelerometer (g): {:.2?}", motion.accel);
    if let Some(pace) = Pace::of(gaps) {
        println!("{pace}");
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
