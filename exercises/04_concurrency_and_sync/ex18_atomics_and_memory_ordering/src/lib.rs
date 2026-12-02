//! Exercise 18: Atomics, `Acquire`/`Release` Publication & CAS Loops

use std::sync::atomic::{AtomicU64, Ordering};

pub struct AtomicMax {
    max: AtomicU64,
}

impl AtomicMax {
    pub const fn new(initial: u64) -> Self {
        Self {
            max: AtomicU64::new(initial),
        }
    }

    /// Update maximum atomically using a `compare_exchange_weak` CAS loop
    /// (with `Ordering::AcqRel` on success, `Ordering::Acquire` on failure).
    /// Returns the new maximum after this observation.
    pub fn observe(&self, val: u64) -> u64 {
        // TODO: implement CAS loop
        let _ = (self, val);
        todo!()
    }

    pub fn load(&self) -> u64 {
        self.max.load(Ordering::Acquire)
    }
}
