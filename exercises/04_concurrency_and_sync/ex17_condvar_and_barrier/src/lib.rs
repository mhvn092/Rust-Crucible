//! Exercise 17: `Condvar::wait_while` & Reusable Generation-Isolated Barrier

use std::sync::{Condvar, Mutex};

/// Reusable N-party barrier implemented from scratch with `Mutex` + `Condvar`.
/// Must prevent slow wakeups from generation G from corrupting generation G+1!
pub struct CyclicBarrier {
    // TODO: add parties, Mutex<BarrierState { count, generation }>, Condvar
}

impl CyclicBarrier {
    pub fn new(parties: usize) -> Self {
        // TODO: initialize CyclicBarrier
        let _ = parties;
        todo!()
    }

    /// Block until all `parties` threads call `wait()`, returning the arrival index (0..parties-1).
    pub fn wait(&self) -> usize {
        // TODO: wait_while generation hasn't advanced; N-th thread advances generation & notify_all()
        todo!()
    }
}
