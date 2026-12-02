//! Exercise 26: `tokio::select!` Cancellation Safety
//!
//! Trap:
//! If a branch inside `tokio::select!` awaits an async helper that reads multiple items
//! into a local `Vec` and another branch fires first, that local `Vec` is DROPPED and lost!
//! Keep the accumulator buffer OUTSIDE `tokio::select!` and only await cancel-safe
//! single-item `recv()` calls inside `select!`!

use tokio::sync::mpsc;
use tokio::time::Duration;

/// Merge and batch items from `rx_a` and `rx_b`:
/// - Flush a batch whenever `buf.len() == batch_size` OR `flush_interval` ticks (if non-empty).
/// - Stop cleanly when BOTH channels close, flushing any final partial batch.
/// - ZERO items may be lost due to `tokio::select!` branch cancellation!
pub async fn collect_batches_cancel_safe<T: Send>(
    mut rx_a: mpsc::Receiver<T>,
    mut rx_b: mpsc::Receiver<T>,
    batch_size: usize,
    flush_interval: Duration,
) -> Vec<Vec<T>> {
    // TODO: track closed_a / closed_b (`Some(v) => ...`, `None => disabled`),
    // flush on batch_size or interval.tick(), and flush remaining when both close!
    let _ = (&mut rx_a, &mut rx_b, batch_size, flush_interval);
    todo!()
}
