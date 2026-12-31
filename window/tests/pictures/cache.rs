use super::*;

fn cache(limit: usize) -> Cache<&'static str, usize> {
    Cache {
        entries: Vec::new(),
        limit,
    }
}

#[test]
fn makes_each_value_once() {
    let mut cache = cache(10);
    assert_eq!(cache.get(&"a", || (1, 4)), 1);
    assert_eq!(cache.get(&"a", || unreachable!()), 1);
}

#[test]
fn forgets_what_was_used_longest_ago() {
    let mut cache = cache(10);
    cache.get(&"a", || (1, 4));
    cache.get(&"b", || (2, 4));
    cache.get(&"a", || unreachable!());
    cache.get(&"c", || (3, 4));
    assert_eq!(cache.get(&"a", || unreachable!()), 1);
    assert_eq!(cache.get(&"b", || (20, 4)), 20);
    // One that is too large on its own still works.
    assert_eq!(cache.get(&"d", || (5, 99)), 5);
    assert_eq!(cache.entries.len(), 1);
}
