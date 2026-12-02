//! Exercise 23: `let _ = guard` Trap, Struct Drop Order & `Hash`/`Eq` Invariant
//!
//! Gotchas:
//! 1. `let _ = expr;` drops `expr` IMMEDIATELY on that line; `let _g = expr;` holds it until scope end!
//! 2. Struct fields drop in DECLARATION ORDER (top to bottom).
//! 3. If `a == b`, `hash(a)` MUST equal `hash(b)`!

use std::hash::{Hash, Hasher};
use std::sync::Mutex;

/// Case-insensitive key wrapper where `PartialEq`, `Eq`, and `Hash` MUST agree!
#[derive(Debug, Clone)]
pub struct CaseInsensitiveKey(pub String);

impl PartialEq for CaseInsensitiveKey {
    fn eq(&self, other: &Self) -> bool {
        // TODO: compare ignoring ASCII case
        let _ = other;
        todo!()
    }
}

impl Eq for CaseInsensitiveKey {}

impl Hash for CaseInsensitiveKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // TODO: hash lowercased bytes so equal keys ALWAYS hash identically!
        let _ = state;
        todo!()
    }
}

/// Acquire `mu`, verify `try_lock` FAILS while the guard is held (bind to `_guard`, NOT `_`!),
/// increment `*guard += 1`, and return true iff `mu.try_lock().is_err()` succeeded while held.
pub fn verify_lock_held(mu: &Mutex<i32>) -> bool {
    // TODO: bind `let mut _guard = mu.lock().unwrap();` (NOT `let _ = ...`), check try_lock().is_err(), increment
    let _ = mu;
    todo!()
}
