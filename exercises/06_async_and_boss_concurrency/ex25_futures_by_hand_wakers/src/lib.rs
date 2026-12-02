//! Exercise 25: Hand-Rolled `Future::poll` & `Waker` Mechanics (No async/await inside!)

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

#[derive(Debug, PartialEq, Eq)]
pub struct RecvError;

struct Shared<T> {
    value: Option<T>,
    closed: bool,
    waker: Option<Waker>,
}

pub struct OneshotSender<T> {
    shared: Arc<Mutex<Shared<T>>>,
}

pub struct OneshotReceiver<T> {
    shared: Arc<Mutex<Shared<T>>>,
}

pub fn oneshot<T>() -> (OneshotSender<T>, OneshotReceiver<T>) {
    let shared = Arc::new(Mutex::new(Shared {
        value: None,
        closed: false,
        waker: None,
    }));
    (
        OneshotSender {
            shared: shared.clone(),
        },
        OneshotReceiver { shared },
    )
}

impl<T> OneshotSender<T> {
    /// Deliver `val` to the receiver and wake any parked `Waker` (outside the lock!).
    pub fn send(self, val: T) -> Result<(), T> {
        // TODO: store value, take waker, drop lock, call waker.wake()
        let _ = val;
        todo!()
    }
}

impl<T> Drop for OneshotSender<T> {
    fn drop(&mut self) {
        // TODO: if value wasn't sent yet, mark closed=true and wake any parked Waker!
    }
}

impl<T> Future for OneshotReceiver<T> {
    type Output = Result<T, RecvError>;

    /// Poll manually:
    /// - If `value.take()` is `Some(v)`, return `Poll::Ready(Ok(v))`.
    /// - Else if `closed`, return `Poll::Ready(Err(RecvError))`.
    /// - Else store `cx.waker().clone()` and return `Poll::Pending` (preventing missed wakeups!).
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // TODO: implement Future::poll by hand
        let _ = cx;
        todo!()
    }
}
