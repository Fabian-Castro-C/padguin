//! Lets a button act like several at once, by adding and taking away one at a time.

use padguin::remap;

/// Whether this one is among those that a button acts like.
pub fn includes(all: &str, one: &str) -> bool {
    parts(all).any(|part| part == one)
}

/// The same with one more, or without it if it was there. `None` if there are none left.
pub fn toggle(all: &str, one: &str) -> Option<String> {
    let mut rest: Vec<_> = parts(all).filter(|part| *part != one).collect();
    if !includes(all, one) {
        rest.push(one);
    }
    let rest = rest.join("+");
    // In the order of the configuration.
    (!rest.is_empty()).then(|| remap::target(&rest).unwrap_or(rest))
}

fn parts(all: &str) -> impl Iterator<Item = &str> {
    let all = all.split('+').map(str::trim);
    all.filter(|part| !part.is_empty() && *part != remap::NOTHING)
}

#[cfg(test)]
#[path = "../tests/several.rs"]
mod tests;
