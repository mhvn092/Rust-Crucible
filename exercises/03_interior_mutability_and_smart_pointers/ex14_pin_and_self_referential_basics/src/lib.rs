//! Exercise 14: `Pin<Box<T>>`, `PhantomPinned` & Self-Referential Structs
//!
//! Why `Pin` exists (the foundation of `async` state machines in Rust!):
//! Moving a self-referential struct invalidates any internal pointer to its own fields.
//! Marking a struct `!Unpin` with `PhantomPinned` and heap-pinning it via `Box::pin`
//! guarantees its memory address never changes until it is dropped.

use std::marker::PhantomPinned;
use std::pin::Pin;

pub struct SelfRef {
    data: String,
    slice_ptr: *const str,
    _pin: PhantomPinned,
}

impl SelfRef {
    /// Allocate `SelfRef` on the heap via `Box::pin`, then initialize `slice_ptr`
    /// to point at `self.data.as_str()` so it remains valid at its pinned address!
    pub fn new(text: impl Into<String>) -> Pin<Box<Self>> {
        // TODO: create boxed pinned SelfRef, then set slice_ptr using Pin::as_mut & get_unchecked_mut
        let _ = text.into();
        todo!()
    }

    pub fn data(&self) -> &str {
        &self.data
    }

    /// Dereference the internal self-pointer safely (valid because SelfRef is pinned!).
    pub fn via_self_ptr(&self) -> &str {
        // TODO: safely return `&*self.slice_ptr`
        todo!()
    }
}
