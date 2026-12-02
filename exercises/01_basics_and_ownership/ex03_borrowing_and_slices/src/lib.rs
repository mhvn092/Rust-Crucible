//! Exercise 03: Borrowing Rules, Slices & Non-Lexical Lifetimes (NLL)
//!
//! Key Rust rules:
//! - You may have EITHER many `&T` shared borrows OR one `&mut T` exclusive borrow, never both.
//! - Accept `&str` / `&[T]` instead of `&String` / `&Vec<T>` so callers aren't forced to allocate.
//! - Under NLL, a borrow ends at its last usage, allowing subsequent `&mut` borrows in the same scope.

/// Return the longest `&str` slice from `words` (ties broken by first occurrence).
/// Return `None` if `words` is empty.
pub fn longest_word<'a>(words: &[&'a str]) -> Option<&'a str> {
    // TODO: find the longest slice without allocating Strings
    todo!()
}

/// Normalize whitespace in `nums`: double every positive element in-place,
/// and return the count of modified elements.
pub fn double_positives(nums: &mut [i32]) -> usize {
    // TODO: iterate `nums.iter_mut()`, double values > 0, count them
    todo!()
}

/// Demonstrate NLL: borrow `buf` immutably to find the first zero index (if any),
/// then mutably replace `buf[idx]` with `replacement` (or push `replacement` if no zero found).
pub fn replace_first_zero_or_push(buf: &mut Vec<i32>, replacement: i32) {
    // TODO: find position of first 0 (shared borrow ends), then mutate buf
    let _ = (buf, replacement);
    todo!()
}
