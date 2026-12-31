use padguin::gamepad::Mode;
use padguin::named::Named;

use super::*;

#[test]
fn the_help_names_every_gamepad() {
    let words: Vec<&str> = USAGE.split([' ', ',', '\n']).collect();
    for (_, name) in Mode::VALUES {
        assert!(words.contains(name), "{name} is missing");
    }
}

#[test]
fn the_help_fits_in_a_terminal() {
    for line in USAGE.lines() {
        assert!(line.len() <= 80, "too long: {line}");
    }
}
