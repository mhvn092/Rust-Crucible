//! Exercise 09: Explicit Lifetimes (`'a`, `'b`) & Split Borrowing
//!
//! Borrow-checker mastery:
//! - Independent lifetimes `'a` and `'b` prevent over-constraining the shorter borrow!
//! - Splitting `&mut [T]` into disjoint halves (`split_at_mut`) or borrowing distinct
//!   struct fields simultaneously is completely safe and zero-cost.

/// Struct borrowing two slices with independent lifetimes.
pub struct PairView<'a, 'b> {
    pub left: &'a str,
    pub right: &'b str,
}

impl<'a, 'b> PairView<'a, 'b> {
    pub fn new(left: &'a str, right: &'b str) -> Self {
        Self { left, right }
    }

    /// Return `self.left` — notice the return lifetime is `'a`, NOT `'b`!
    pub fn take_left(&self) -> &'a str {
        // TODO: return self.left
        todo!()
    }
}

/// Return a slice after `delim` in `input`, preserving input's lifetime `'a`
/// even if `delim` has a shorter lifetime `'b`!
pub fn after_delim<'a, 'b>(input: &'a str, delim: &'b str) -> Option<&'a str> {
    // TODO: use input.split_once(delim).map(|(_, rest)| rest)
    let _ = (input, delim);
    todo!()
}

/// Swap elements at `i` and `j` using `slice.split_at_mut` (WITHOUT `slice.swap`, just for practice!)
/// Return `false` if `i >= slice.len()` or `j >= slice.len()`. If `i == j`, return `true`.
pub fn manual_swap<T>(slice: &mut [T], i: usize, j: usize) -> bool {
    // TODO: split slice cleanly at max(i, j) so both `&mut` elements coexist safely
    let _ = (slice, i, j);
    todo!()
}

/// Struct demonstrating field-level split borrowing.
pub struct DualCounters {
    pub reads: Vec<u64>,
    pub writes: Vec<u64>,
}

impl DualCounters {
    /// Return mutable references to BOTH `reads` and `writes` simultaneously!
    pub fn parts_mut(&mut self) -> (&mut Vec<u64>, &mut Vec<u64>) {
        // TODO: return (&mut self.reads, &mut self.writes)
        todo!()
    }
}
