use std::cell::Cell;
use std::rc::Rc;

use super::*;
use crate::mouse::Pointing;

struct NoMouse;

impl Pointer for NoMouse {
    fn update(&mut self, _: &Pointing) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn tries_again_after_a_while() {
    let (works, tries) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(0)));
    let (can, count) = (works.clone(), tries.clone());
    let mut mice = Mice::new(move || {
        count.set(count.get() + 1);
        match can.get() {
            true => Ok(Box::new(NoMouse) as Mouse),
            false => Err(io::Error::other("no access")),
        }
    });
    let start = Instant::now();
    // A controller asks more than a hundred times per second.
    for _ in 0..10 {
        assert!(mice.create(start).is_none());
    }
    assert_eq!((tries.get(), mice.problem()), (1, Some("no access")));
    works.set(true);
    assert!(mice.create(start + RETRY_AFTER).is_some());
    assert_eq!((tries.get(), mice.problem()), (2, None));
}
