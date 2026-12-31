//! Keeps what was used last, up to a limit.

/// Enough for every page on a large screen with twice the usual density.
const LIMIT: usize = 24 << 20;

/// Those used last come last.
pub struct Cache<K, V> {
    entries: Vec<(K, V, usize)>,
    limit: usize,
}

impl<K, V> Default for Cache<K, V> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            limit: LIMIT,
        }
    }
}

impl<K: Clone + PartialEq, V: Clone> Cache<K, V> {
    /// Finds a value, or makes it. `make` also tells how many bytes it takes.
    pub fn get(&mut self, key: &K, make: impl FnOnce() -> (V, usize)) -> V {
        let entry = match self.entries.iter().position(|(k, _, _)| k == key) {
            Some(i) => self.entries.remove(i),
            None => {
                let (value, size) = make();
                (key.clone(), value, size)
            }
        };
        let value = entry.1.clone();
        self.entries.push(entry);
        while self.size() > self.limit && self.entries.len() > 1 {
            self.entries.remove(0);
        }
        value
    }

    fn size(&self) -> usize {
        self.entries.iter().map(|(_, _, size)| size).sum()
    }
}

#[cfg(test)]
#[path = "../../tests/pictures/cache.rs"]
mod tests;
