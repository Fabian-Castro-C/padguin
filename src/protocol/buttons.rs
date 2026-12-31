//! The button bit field shared by every Switch 2 controller.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Buttons(pub u32);

macro_rules! buttons {
    ($($name:ident = $bit:literal, $label:literal;)*) => {
        impl Buttons {
            $(pub const $name: Self = Self(1 << $bit);)*
            pub const ALL: &'static [(Self, &'static str)] = &[$((Self::$name, $label)),*];
        }
    };
}

buttons! {
    Y = 0, "Y";
    X = 1, "X";
    B = 2, "B";
    A = 3, "A";
    RIGHT_SR = 4, "RightSR";
    RIGHT_SL = 5, "RightSL";
    R = 6, "R";
    ZR = 7, "ZR";
    MINUS = 8, "Minus";
    PLUS = 9, "Plus";
    RIGHT_STICK = 10, "RStick";
    LEFT_STICK = 11, "LStick";
    HOME = 12, "Home";
    CAPTURE = 13, "Capture";
    C = 14, "C";
    DOWN = 16, "Down";
    UP = 17, "Up";
    RIGHT = 18, "Right";
    LEFT = 19, "Left";
    LEFT_SR = 20, "LeftSR";
    LEFT_SL = 21, "LeftSL";
    L = 22, "L";
    ZL = 23, "ZL";
    GR = 24, "GR";
    GL = 25, "GL";
}

/// Other names that people use for some buttons.
const ALIASES: [(Buttons, &str); 4] = [
    (Buttons::LEFT_STICK, "L3"),
    (Buttons::RIGHT_STICK, "R3"),
    // What they do on a PS5 gamepad.
    (Buttons::CAPTURE, "Touchpad"),
    (Buttons::C, "Mute"),
];

impl std::ops::BitOr for Buttons {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl Buttons {
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Finds one button by name, in upper or lower case.
    pub fn parse(name: &str) -> Option<Self> {
        let mut all = Self::ALL.iter().chain(&ALIASES);
        all.find(|(_, n)| n.eq_ignore_ascii_case(name))
            .map(|&(button, _)| button)
    }

    pub fn names(self) -> Vec<&'static str> {
        Self::ALL
            .iter()
            .filter(|(b, _)| self.contains(*b))
            .map(|&(_, name)| name)
            .collect()
    }
}

#[cfg(test)]
#[path = "../../tests/protocol/buttons.rs"]
mod tests;
