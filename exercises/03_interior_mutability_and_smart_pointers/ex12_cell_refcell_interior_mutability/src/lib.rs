//! Exercise 12: `Cell<T>` & `RefCell<T>` Interior Mutability and Dynamic Borrow Traps

use std::cell::{Cell, RefCell};

pub struct CachedLen {
    text: RefCell<String>,
    dirty: Cell<bool>,
    cached: Cell<usize>,
}

impl CachedLen {
    pub fn new(initial: &str) -> Self {
        Self {
            text: RefCell::new(initial.to_owned()),
            dirty: Cell::new(true),
            cached: Cell::new(0),
        }
    }

    /// Append `more` through `&self` (interior mutability) and mark `dirty = true`.
    /// Must NOT hold a `Ref`/`RefMut` longer than needed!
    pub fn push(&self, more: &str) {
        // TODO: borrow_mut text, push_str, set dirty = true
        let _ = more;
        todo!()
    }

    /// Return byte length using `&self`, caching the result in `self.cached` if `self.dirty` is true.
    pub fn len(&self) -> usize {
        // TODO: if dirty, borrow text, compute len, store in cached, set dirty=false
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Safely inspect and mutate a `RefCell<Vec<i32>>` without triggering a `BorrowMutError` panic:
/// First read the current max (scope the `Ref` drop!), THEN push `max + 1` (or `1` if empty).
pub fn push_next_max(cell: &RefCell<Vec<i32>>) -> i32 {
    // TODO: compute next value in a scoped block so the immutable Ref drops before borrow_mut!
    let _ = cell;
    todo!()
}
