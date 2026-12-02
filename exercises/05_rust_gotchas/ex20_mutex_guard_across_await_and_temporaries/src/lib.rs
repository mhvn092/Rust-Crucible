//! Exercise 20: Temporary Lifetime Extension & MutexGuard Deadlock Trap
//!
//! Classic Rust footgun:
//! ```rust,ignore
//! if let Some(v) = map.lock().unwrap().get(k) {
//!     // `MutexGuard` is STILL ALIVE here until the end of the `if let` / `else`!
//!     // Calling `map.lock()` again inside this block DEADLOCKS!
//! }
//! ```

use std::collections::HashMap;
use std::sync::Mutex;

/// Look up `key` in `map`; if present, return `Some(val + 1)` AND update `map[key] = val + 1`.
/// Must NOT deadlock by holding the MutexGuard from the `if let` across a second `.lock()`!
pub fn increment_if_present(map: &Mutex<HashMap<String, i32>>, key: &str) -> Option<i32> {
    // TODO: acquire lock ONCE (or drop guard before re-locking!) and update cleanly
    let _ = (map, key);
    todo!()
}
