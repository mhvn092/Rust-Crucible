//! Exercise 32: Async Concurrent DAG Task Scheduler
//!
//! Final Boss Challenge:
//! - Validate duplicate task IDs, unknown dependencies, self-dependencies, and cycles
//!   (via Kahn's algorithm -> `DagError::CycleDetected`) BEFORE spawning any tasks.
//! - Execute ready tasks dynamically with up to `max_concurrency` tasks in flight
//!   (a dependent task starts IMMEDIATELY when its deps finish, NOT level-by-level!).
//! - On first task `Err(E)`, fail fast by aborting/cancelling remaining in-flight tasks!

use std::future::Future;
use std::pin::Pin;

#[derive(Debug, PartialEq, Eq)]
pub enum DagError<E> {
    CycleDetected,
    InvalidDag(&'static str),
    TaskFailed(E),
}

pub type BoxTask<E> = Box<dyn FnOnce() -> Pin<Box<dyn Future<Output = Result<(), E>> + Send>> + Send>;

pub struct Task<E> {
    pub id: String,
    pub deps: Vec<String>,
    pub run: BoxTask<E>,
}

/// Run the task DAG concurrently bounded by `max_concurrency`.
pub async fn run_dag<E: Send + 'static>(
    tasks: Vec<Task<E>>,
    max_concurrency: usize,
) -> Result<(), DagError<E>> {
    // TODO: validate graph + Kahn cycle check, then run dynamic ready-queue with Semaphore + mpsc/JoinSet
    let _ = (tasks, max_concurrency);
    todo!()
}
