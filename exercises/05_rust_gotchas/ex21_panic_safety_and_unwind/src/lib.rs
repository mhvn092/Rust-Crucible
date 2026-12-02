//! Exercise 21: Panic / Unwind Safety in Mutating APIs
//!
//! Gotcha:
//! If you `std::mem::take(&mut self.items)` to temporarily own a `Vec<T>`, run a
//! user callback `f(&mut items)`, and `f` PANICS, `self.items` would be left EMPTY
//! when caught by `catch_unwind` unless a `Drop` guard restores `items` on unwind!

pub struct Bag<T> {
    items: Vec<T>,
}

impl<T> Bag<T> {
    pub fn new(items: Vec<T>) -> Self {
        Self { items }
    }

    pub fn items(&self) -> &[T] {
        &self.items
    }

    /// Take ownership of `self.items` into a local `Drop`-guarded container, run `f(&mut vec)`,
    /// and GUARANTEE `self.items` is restored even if `f` panics!
    pub fn with_items_unwind_safe<F>(&mut self, f: F)
    where
        F: FnOnce(&mut Vec<T>),
    {
        // TODO: move self.items into a local Drop guard that writes it back on drop (normal or unwind!)
        let _ = f;
        todo!()
    }
}
