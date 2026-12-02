use ex30_fifo_weighted_semaphore::*;
use std::sync::Arc;
use tokio::time::{sleep, timeout, Duration};

#[tokio::test]
async fn test_fifo_fairness_and_head_drop_unblocks_behind() {
    let sem = Arc::new(WeightedSemaphore::new(10));
    let p6 = sem.acquire(6).await.unwrap(); // 4 free

    // Heavy waiter (8) queues at head
    let sem_h = sem.clone();
    let heavy = tokio::spawn(async move {
        timeout(Duration::from_millis(30), sem_h.acquire(8))
            .await
            .is_err()
    });
    sleep(Duration::from_millis(10)).await;

    // Even though 4 is free, try_acquire(2) MUST fail to respect FIFO fairness!
    assert!(sem.try_acquire(2).is_none());

    // Light waiter (2) queues behind heavy
    let sem_l = sem.clone();
    let light = tokio::spawn(async move { sem_l.acquire(2).await.is_ok() });

    // Once heavy times out and drops its future, light MUST wake up immediately!
    assert!(heavy.await.unwrap());
    assert!(timeout(Duration::from_millis(150), light).await.unwrap().unwrap());

    drop(p6);
    assert!(sem.try_acquire(10).is_some(), "capacity leaked!");
}
