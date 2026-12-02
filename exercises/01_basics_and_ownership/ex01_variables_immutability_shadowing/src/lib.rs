//! Exercise 01: Immutability, Shadowing, Checked Math & Tuple Destructuring
//!
//! Key Rust rules:
//! - Bindings are IMMUTABLE by default (`let x = 5;`); add `mut` only when mutation is needed.
//! - Shadowing (`let x = x.trim(); let x = x.len();`) lets you reuse a name with a new type.
//! - Arithmetic overflow panics in debug builds; use `checked_add` / `saturating_sub`.

/// Parse `raw`, trim whitespace, shadow it into its byte length, and return `(trimmed_len, raw_len)`.
/// Example: `"  hi "` -> `(2, 5)`
pub fn shadow_lengths(raw: &str) -> (usize, usize) {
    // TODO: shadow `raw_len = raw.len()`, then trim and measure length
    todo!()
}

/// Add `a` and `b` safely using `checked_add`, returning `None` on overflow.
pub fn safe_add(a: u32, b: u32) -> Option<u32> {
    // TODO: use a.checked_add(b)
    todo!()
}

/// Swap a 2-tuple `(a, b)` into `(b, a)` using destructuring.
pub fn swap_pair<A, B>(pair: (A, B)) -> (B, A) {
    // TODO: destructure pair and return swapped tuple
    todo!()
}

/// Sum elements using a `let mut` accumulator, clamping at `u32::MAX` (`saturating_add`).
pub fn saturating_sum(nums: &[u32]) -> u32 {
    // TODO: accumulate with saturating_add
    todo!()
}
