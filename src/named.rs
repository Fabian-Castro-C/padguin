//! Choices that have a name in commands, files and messages between processes.

pub trait Named: Copy + PartialEq + 'static {
    const VALUES: &[(Self, &str)];

    fn name(self) -> &'static str {
        let named = Self::VALUES.iter().find(|(value, _)| *value == self);
        named.map_or("", |(_, name)| name)
    }

    /// The next one in the list, or the one before. It goes around.
    fn beside(self, up: bool) -> Self {
        let count = Self::VALUES.len();
        let at = Self::VALUES.iter().position(|(value, _)| *value == self);
        let by = if up { 1 } else { count - 1 };
        Self::VALUES[(at.unwrap_or(0) + by) % count].0
    }

    fn parse(text: &str) -> Option<Self> {
        let named = Self::VALUES.iter().find(|(_, name)| *name == text.trim());
        named.map(|(value, _)| *value)
    }
}
