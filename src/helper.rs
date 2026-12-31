//! Finds the small programs that have the few privileges Padguin needs.

use std::path::PathBuf;

/// Where packages put them, and where `scripts/install.sh` does.
#[cfg(not(test))]
const FOLDERS: [&str; 2] = ["/usr/lib/padguin", "/usr/local/libexec"];
/// Tests use the ones that were just compiled.
#[cfg(test)]
const FOLDERS: [&str; 1] = [concat!(env!("CARGO_MANIFEST_DIR"), "/target/debug")];

pub fn find(name: &str) -> Option<PathBuf> {
    let paths = FOLDERS
        .iter()
        .map(|folder| PathBuf::from(folder).join(name));
    paths.into_iter().find(|path| path.exists())
}
