//! Exercise 31: Tokio Actor Mailbox & Panic-Restarting Supervisor

use std::sync::Arc;
use tokio::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorState {
    Running,
    Stopped,
    Exhausted,
}

#[derive(Debug, Clone, Copy)]
pub struct RestartPolicy {
    pub max_restarts: usize,
    pub within: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SendError {
    Stopped,
}

pub struct Supervisor<M> {
    // TODO: store mailbox Sender (Option under Mutex for stop), supervisor JoinHandle, atomic state & restarts
    _marker: std::marker::PhantomData<M>,
}

impl<M: Send + 'static> Supervisor<M> {
    /// Start an actor + supervisor:
    /// - Pulls messages sequentially from bounded `mpsc::channel(mailbox_size)`.
    /// - If `handler(msg)` panics inside its spawned task (`JoinError::is_panic()`),
    ///   prune restart timestamps older than `policy.within`, record this panic, and
    ///   restart unless `restarts > policy.max_restarts` (entering `ActorState::Exhausted`).
    pub fn start<F>(mailbox_size: usize, policy: RestartPolicy, handler: F) -> Arc<Self>
    where
        F: FnMut(M) + Send + Sync + Clone + 'static,
    {
        // TODO: spawn supervision loop managing actor restarts over shared Arc<tokio::sync::Mutex<mpsc::Receiver<M>>>
        let _ = (mailbox_size, policy, handler);
        todo!()
    }

    pub async fn send(&self, msg: M) -> Result<(), SendError> {
        // TODO: send message on mailbox sender; map closed/dropped sender to Err(SendError::Stopped)
        let _ = msg;
        todo!()
    }

    pub async fn stop(&self) {
        // TODO: drop mailbox sender so queued messages drain, then await supervisor completion
        todo!()
    }

    pub fn state(&self) -> ActorState {
        // TODO: load atomic state
        todo!()
    }

    pub fn restarts(&self) -> usize {
        // TODO: load atomic restart count
        todo!()
    }
}
