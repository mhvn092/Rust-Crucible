//! Exercise 29: Async Token Bucket Rate Limiter (Drop-Safe Reservation!)
//!
//! Crucial Async Rust pattern:
//! - NEVER hold `std::sync::MutexGuard` across `.await`!
//! - If `acquire_n(n).await` reserves tokens for `wait_dur`, starts sleeping, and the
//!   caller DROPS the future (e.g. `tokio::time::timeout`), a `Drop` guard on the
//!   reservation MUST refund those unused tokens so capacity is never leaked!

use std::sync::Arc;
use tokio::time::{Duration, Instant};

#[derive(Debug, PartialEq, Eq)]
pub enum LimitError {
    ExceedsBurst,
}

pub trait Clock: Send + Sync + 'static {
    fn now(&self) -> Instant;
}

pub struct TokioClock;
impl Clock for TokioClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

pub struct RateLimiter {
    // TODO: store Arc<Mutex<LimiterState>> + rate_per_sec + burst + Arc<dyn Clock>
}

impl RateLimiter {
    pub fn new(rate_per_sec: f64, burst: usize, clock: Arc<dyn Clock>) -> Self {
        // TODO: initialize RateLimiter with full burst tokens
        let _ = (rate_per_sec, burst, clock);
        todo!()
    }

    pub fn try_acquire(&self, n: usize) -> bool {
        // TODO: refill from clock.now() and consume n if tokens >= n
        let _ = n;
        todo!()
    }

    /// Acquire `n` tokens asynchronously.
    /// Return `Err(LimitError::ExceedsBurst)` if `n > burst`.
    /// Must refund reserved tokens via a `Drop` guard if the future is dropped while waiting!
    pub async fn acquire(&self, n: usize) -> Result<(), LimitError> {
        // TODO: lock, reserve, DROP lock, sleep with Drop refund guard, disarm guard on wake!
        let _ = n;
        todo!()
    }
}
