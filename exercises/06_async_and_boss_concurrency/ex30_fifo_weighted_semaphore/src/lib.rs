//! Exercise 30: Async FIFO-Fair Weighted Semaphore
//!
//! Boss Concurrency Challenge:
//! - `acquire(n).await` MUST NOT starve heavy requests under a flood of small requests.
//! - If a heavy waiter at the FRONT of the FIFO queue is cancelled (future dropped),
//!   smaller waiters queued behind it MUST wake up immediately!
//! - If a waiter is granted capacity concurrently right as its future is dropped,
//!   its `Drop` guard MUST call `release(n)` so capacity is never leaked!

#[derive(Debug, PartialEq, Eq)]
pub enum AcquireError {
    ExceedsMax,
}

pub struct WeightedSemaphore {
    // TODO: store Mutex<SemState { max, cur, waiters: VecDeque<Arc<Waiter>> }>
}

pub struct Permit<'a> {
    sem: &'a WeightedSemaphore,
    weight: u64,
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        self.sem.release(self.weight);
    }
}

impl WeightedSemaphore {
    pub fn new(max_weight: u64) -> Self {
        // TODO: initialize WeightedSemaphore
        let _ = max_weight;
        todo!()
    }

    pub fn try_acquire(&self, n: u64) -> Option<Permit<'_>> {
        // TODO: succeed iff waiters is empty AND cur + n <= max
        let _ = n;
        todo!()
    }

    pub async fn acquire(&self, n: u64) -> Result<Permit<'_>, AcquireError> {
        // TODO: FIFO queue + Notify + Drop guard handling both ungranted removal (waking peers!) and granted refund
        let _ = n;
        todo!()
    }

    fn release(&self, n: u64) {
        // TODO: subtract n and wake consecutive fitting head waiters
        let _ = n;
        todo!()
    }
}
