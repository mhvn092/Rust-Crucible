//! Exercise 08: Custom `Iterator`, Zero-Cost Combinators & `Fn` / `FnMut` / `FnOnce`

/// Infinite Fibonacci iterator yielding 0, 1, 1, 2, 3, 5, ... (checked_add stops at overflow).
pub struct Fibonacci {
    // TODO: track curr: u64, next: u64 (or Option states)
}

impl Fibonacci {
    pub fn new() -> Self {
        // TODO: initialize at 0, 1
        todo!()
    }
}

impl Default for Fibonacci {
    fn default() -> Self {
        Self::new()
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        // TODO: yield current value and advance using checked_add
        todo!()
    }
}

/// Apply `f` (`FnMut`) to consecutive overlapping pairs `(slice[i], slice[i+1])` via `.windows(2)`
/// and return the collected results.
pub fn map_pairs<T, R>(slice: &[T], mut f: impl FnMut(&T, &T) -> R) -> Vec<R> {
    // TODO: use slice.windows(2) and f(&w[0], &w[1])
    let _ = (slice, &mut f);
    todo!()
}

/// Run `init` (`FnOnce`) once to create state `S`, then run `step` (`FnMut`) `times` times.
pub fn fold_steps<S, FInit, FStep>(times: usize, init: FInit, mut step: FStep) -> S
where
    FInit: FnOnce() -> S,
    FStep: FnMut(&mut S, usize),
{
    // TODO: initialize state via init(), loop 0..times calling step(&mut state, i)
    let _ = (times, init, &mut step);
    todo!()
}
