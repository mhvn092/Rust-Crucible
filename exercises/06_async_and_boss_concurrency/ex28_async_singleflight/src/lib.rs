//! Exercise 28: Async `Singleflight<K, V>` (Drop-Safe Coalescing + Panic Isolation)
//!
//! Hardest Async Rust insight:
//! In Rust, cancellation means DROPPING a future mid-`.await`!
//! If caller #1's future is dropped (e.g. via `tokio::time::timeout`), you MUST NOT
//! cancel the shared computation while caller #2 is still awaiting it!
//! Spawn the shared future on `tokio::spawn`, broadcast completion via `watch` / `Notify`,
//! and surface panics cleanly as `SingleflightError::Panicked`!

use std::future::Future;
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SingleflightError<E> {
    Inner(E),
    Panicked,
}

pub struct Singleflight<K, V, E> {
    // TODO: store Mutex<HashMap<K, Arc<Call<V, E>>>> (remember std::sync::Mutex, NOT held across .await!)
    _marker: std::marker::PhantomData<(K, V, E)>,
}

impl<K, V, E> Default for Singleflight<K, V, E>
where
    K: Eq + Hash + Clone + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
    E: Clone + Send + Sync + 'static,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V, E> Singleflight<K, V, E>
where
    K: Eq + Hash + Clone + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
    E: Clone + Send + Sync + 'static,
{
    pub fn new() -> Self {
        // TODO: initialize Singleflight
        todo!()
    }

    /// Coalesce concurrent `work` calls for `key`, returning `(val, shared)`.
    /// `shared` is `true` if >= 2 callers joined the same execution.
    pub async fn do_call<F, Fut>(&self, key: K, work: F) -> Result<(V, bool), SingleflightError<E>>
    where
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = Result<V, E>> + Send + 'static,
    {
        // TODO: join existing call or spawn new tokio task, await completion without holding std Mutex across .await
        let _ = (key, work);
        todo!()
    }

    pub fn forget(&self, key: &K) {
        // TODO: remove key from active map
        let _ = key;
        todo!()
    }
}
