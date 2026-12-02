//! Exercise 02: Ownership, Move Semantics & `Copy`
//!
//! Key Rust rules:
//! - Every value has a single owner. Assigning or passing a heap type (`String`, `Vec<T>`) MOVES it.
//! - Simple stack types implementing `Copy` (like `i32` or `#[derive(Copy, Clone)]` structs) copy bitwise.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Translate a `Copy` struct without consuming the caller's original copy.
pub fn translate(p: Point, dx: i32, dy: i32) -> Point {
    // TODO: return Point { x: p.x + dx, y: p.y + dy }
    todo!()
}

/// Take ownership of `s`, append `suffix`, and return ownership of the modified `String`
/// along with its new length.
pub fn append_and_return(mut s: String, suffix: &str) -> (String, usize) {
    // TODO: push_str suffix, measure len, return (s, len)
    let _ = &mut s;
    todo!()
}

/// Consume `items` (`Vec<String>`), keep only non-empty strings (uppercased),
/// and return the new `Vec<String>`.
pub fn consume_and_uppercase(items: Vec<String>) -> Vec<String> {
    // TODO: iterate `items.into_iter()`, filter non-empty, uppercase, collect
    todo!()
}
