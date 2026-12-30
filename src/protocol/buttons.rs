//! The button bit field shared by every Switch 2 controller.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Buttons(pub u32);

macro_rules! buttons {
    ($($name:ident = $bit:literal, $label:literal;)*) => {
        impl Buttons {
            $(pub const $name: Self = Self(1 << $bit);)*
            const ALL: &'static [(Self, &'static str)] = &[$((Self::$name, $label)),*];
        }
    };
}

buttons! {
    Y = 0, "Y";
    X = 1, "X";
    B = 2, "B";
    A = 3, "A";
    RIGHT_SR = 4, "SR(R)";
    RIGHT_SL = 5, "SL(R)";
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
    LEFT_SR = 20, "SR(L)";
    LEFT_SL = 21, "SL(L)";
    L = 22, "L";
    ZL = 23, "ZL";
    GR = 24, "GR";
    GL = 25, "GL";
}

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

    pub fn names(self) -> Vec<&'static str> {
        Self::ALL
            .iter()
            .filter(|(b, _)| self.contains(*b))
            .map(|&(_, name)| name)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_what_is_pressed() {
        assert_eq!(Buttons(0x0200_0008).names(), ["A", "GL"]);
        assert!(Buttons::default().names().is_empty());
    }

    #[test]
    fn contains_needs_every_bit() {
        let held = Buttons(Buttons::A.0 | Buttons::B.0);
        assert!(held.contains(Buttons::A));
        assert!(!held.contains(Buttons::X));
        assert!(!Buttons::A.contains(held));
    }
}
