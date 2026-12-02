//! Exercise 27: Bounded Async Worker Pool with Backpressure & Graceful Drain

use std::future::Future;
use std::pin::Pin;
use tokio::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub enum SubmitError {
    Closed,
    Timeout,
}

pub type BoxJob = Pin<Box<dyn Future<Output = ()> + Send>>;

pub struct AsyncPool {
    // TODO: store Option<mpsc::Sender<BoxJob>> (or Arc<Mutex<...>>) and JoinHandle vec
}

impl AsyncPool {
    pub fn new(workers: usize, queue_size: usize) -> Self {
        // TODO: spawn `workers` tokio tasks pulling from shared Async Mutex<mpsc::Receiver<BoxJob>>
        let _ = (workers, queue_size);
        todo!()
    }

    /// Submit an async job with backpressure timeout `wait`.
    /// - Return `Err(SubmitError::Closed)` if `shutdown()` has already been called.
    /// - Return `Err(SubmitError::Timeout)` if the queue stays full past `wait`.
    pub async fn submit<F>(&self, wait: Duration, fut: F) -> Result<(), SubmitError>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        // TODO: clone sender cleanly, call `tokio::time::timeout(wait, tx.send(...))`
        let _ = (wait, fut);
        todo!()
    }

    /// Stop accepting new jobs, close the channel, and await all workers until queued jobs drain.
    pub async fn shutdown(&self) {
        // TODO: drop sender so workers exit after draining, then await all worker JoinHandles
        todo!()
    }
}
