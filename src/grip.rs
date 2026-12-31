//! What to do with a left and a right Joy-Con.

use crate::named::Named;
use crate::settings::Setting;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Grip {
    /// Use them as one controller.
    #[default]
    Joined,
    /// Use each one sideways, as its own controller.
    Separate,
}

impl Named for Grip {
    const VALUES: &[(Self, &str)] = &[(Self::Joined, "joined"), (Self::Separate, "separate")];
}

impl Setting for Grip {
    const KEY: &str = "grip";
}
