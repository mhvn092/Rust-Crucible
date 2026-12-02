//! Exercise 22: `usize` Underflow, UTF-8 Slice Boundary Panics & `chunks_exact`

/// Safely truncate `s` to at most `max_bytes` WITHOUT panicking on multi-byte UTF-8 boundaries!
/// Example: `"Go🚀"` (6 bytes): `truncate_utf8("Go🚀", 4)` -> `"Go"` (NOT a panic inside 🚀!).
pub fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    // TODO: clamp max_bytes to s.len(), walk down while !s.is_char_boundary(end)
    let _ = (s, max_bytes);
    todo!()
}

/// Count how many adjacent pairs in `nums` are strictly increasing (`nums[i] < nums[i+1]`),
/// WITHOUT panicking on `0usize - 1` when `nums` is empty!
pub fn count_increasing_pairs(nums: &[i32]) -> usize {
    // TODO: use nums.windows(2) instead of `0..nums.len() - 1`
    let _ = nums;
    todo!()
}
