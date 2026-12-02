//! Exercise 15: `std::thread::scope` & `mpsc` Channels

/// Square every element in `nums` IN-PLACE using `std::thread::scope` with up to
/// `threads` scoped threads borrowing disjoint chunks of `nums` (zero `Arc` needed!).
pub fn parallel_square(nums: &mut [i64], threads: usize) {
    // TODO: split nums into chunks_mut and spawn scoped threads
    let _ = (nums, threads);
    todo!()
}

/// Fan-out `tasks` across `workers` threads and collect results via `std::sync::mpsc::channel`,
/// preserving the original order `(idx, result)`.
pub fn fan_out_compute<T, R, F>(tasks: Vec<T>, workers: usize, f: F) -> Vec<R>
where
    T: Send + 'static,
    R: Send + 'static,
    F: Fn(T) -> R + Send + Sync + 'static,
{
    // TODO: dispatch indexed tasks and gather results via mpsc
    let _ = (tasks, workers, f);
    todo!()
}
