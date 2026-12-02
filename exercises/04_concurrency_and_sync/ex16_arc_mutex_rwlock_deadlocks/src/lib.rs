//! Exercise 16: `Arc<Mutex<T>>`, Deadlock-Free Lock Ordering & Self-Transfer Safety

use std::sync::Mutex;

pub struct Account {
    pub id: u64,
    pub balance: Mutex<i64>,
}

impl Account {
    pub fn new(id: u64, initial: i64) -> Self {
        Self {
            id,
            balance: Mutex::new(initial),
        }
    }
}

/// Transfer `amount` from `from` to `to` WITHOUT EVER DEADLOCKING when concurrent
/// threads call `transfer(A, B, 10)` and `transfer(B, A, 10)` simultaneously!
/// - Handle `from.id == to.id` safely (do not double-lock the same Mutex!).
/// - Return `false` if `amount < 0` or `from` has insufficient balance.
pub fn transfer(from: &Account, to: &Account, amount: i64) -> bool {
    // TODO: lock lower-id Account first to establish a global lock order!
    let _ = (from, to, amount);
    todo!()
}
