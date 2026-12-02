use ex28_async_singleflight::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::sync::Notify;
use tokio::time::{sleep, timeout, Duration};

#[tokio::test]
async fn test_async_singleflight_coalesce_drop_and_panic() {
    let sf = Arc::new(Singleflight::<String, i32, &'static str>::new());
    let runs = Arc::new(AtomicUsize::new(0));
    let gate = Arc::new(Notify::new());

    let mut handles = Vec::new();
    for _ in 0..15 {
        let s = sf.clone();
        let r = runs.clone();
        let g = gate.clone();
        handles.push(tokio::spawn(async move {
            s.do_call("k1".into(), move || async move {
                r.fetch_add(1, Ordering::SeqCst);
                g.notified().await;
                Ok(42)
            })
            .await
        }));
    }

    sleep(Duration::from_millis(20)).await;
    gate.notify_waiters();

    for h in handles {
        let (v, shared) = h.await.unwrap().unwrap();
        assert_eq!(v, 42);
        assert!(shared);
    }
    assert_eq!(runs.load(Ordering::SeqCst), 1);

    // Caller 1 times out & drops its future -> Caller 2 MUST still get the result!
    let sf_c1 = sf.clone();
    let c1 = tokio::spawn(async move {
        timeout(
            Duration::from_millis(10),
            sf_c1.do_call("k2".into(), || async move {
                sleep(Duration::from_millis(40)).await;
                Ok(99)
            }),
        )
        .await
    });
    sleep(Duration::from_millis(3)).await;
    let c2 = sf.do_call("k2".into(), || async move {
        panic!("caller 2 should have coalesced, not started fresh!");
    });
    assert!(c1.await.unwrap().is_err()); // timed out
    assert_eq!(c2.await.unwrap(), (99, true));

    // Panic inside work must not poison Singleflight and returns SingleflightError::Panicked
    let res = sf
        .do_call("boom".into(), || async move {
            panic!("kaboom");
        })
        .await;
    assert_eq!(res, Err(SingleflightError::Panicked));
}
