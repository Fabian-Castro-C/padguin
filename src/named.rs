//! Choices that have a name in commands, files and messages between processes.

pub trait Named: Copy + PartialEq + 'static {
    const VALUES: &[(Self, &str)];

    fn name(self) -> &'static str {
        let named = Self::VALUES.iter().find(|(value, _)| *value == self);
        named.map_or("", |(_, name)| name)
    }

    fn parse(text: &str) -> Option<Self> {
        let named = Self::VALUES.iter().find(|(_, name)| *name == text.trim());
        named.map(|(value, _)| *value)
    }
}
