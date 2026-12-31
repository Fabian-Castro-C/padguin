//! The buttons of a mouse.

use std::ops::BitOr;

/// Any number of buttons at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Clicks(u8);

impl Clicks {
    pub const LEFT: Self = Self(1);
    pub const RIGHT: Self = Self(1 << 1);
    pub const MIDDLE: Self = Self(1 << 2);
    pub const BACK: Self = Self(1 << 3);
    pub const FORWARD: Self = Self(1 << 4);
    pub const ALL: Self = Self(0b11111);

    const NAMES: [(Self, &'static str); 5] = [
        (Self::LEFT, "LeftClick"),
        (Self::RIGHT, "RightClick"),
        (Self::MIDDLE, "MiddleClick"),
        (Self::BACK, "BackClick"),
        (Self::FORWARD, "ForwardClick"),
    ];

    /// Finds one by name, in upper or lower case.
    pub fn parse(name: &str) -> Option<Self> {
        let mut names = Self::NAMES.iter();
        let found = names.find(|(_, n)| n.eq_ignore_ascii_case(name));
        found.map(|&(click, _)| click)
    }

    pub fn names(self) -> Vec<&'static str> {
        let held = Self::NAMES.iter().filter(|(c, _)| self.contains(*c));
        held.map(|&(_, name)| name).collect()
    }

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn is_empty(self) -> bool {
        self == Self::default()
    }
}

impl BitOr for Clicks {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
