use ex27_async_worker_pool_backpressure::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::sync::Notify;
use tokio::time::{sleep, Duration};

#[tokio::test]
async fn test_async_pool_backpressure_and_drain() {
    let pool = AsyncPool::new(2, 2);
    let gate = Arc::new(Notify::new());
    let ran = Arc::new(AtomicUsize::new(0));

    for _ in 0..4 {
        let g = gate.clone();
        let r = ran.clone();
        pool.submit(Duration::from_secs(1), async move {
            g.notified().await;
            r.fetch_add(1, Ordering::SeqCst);
        })
        .await
        .unwrap();
    }

    // 5th task hits full queue (2 running + 2 queued) -> Timeout
    let err = pool
        .submit(Duration::from_millis(20), async {})
        .await
        .unwrap_err();
    assert_eq!(err, SubmitError::Timeout);

    // Let workers proceed (send enough permits / notify_waiters)
    sleep(Duration::from_millis(10)).await;
    gate.notify_waiters();
    // Ensure queued 2 also don't hang if notify_waiters ran before they parked:
    let g2 = gate.clone();
    tokio::spawn(async move {
        for _ in 0..10 {
            sleep(Duration::from_millis(5)).await;
            g2.notify_waiters();
        }
    });

    pool.shutdown().await;
    assert_eq!(ran.load(Ordering::SeqCst), 4);
    assert_eq!(
        pool.submit(Duration::from_millis(50), async {}).await,
        Err(SubmitError::Closed)
    );
}
