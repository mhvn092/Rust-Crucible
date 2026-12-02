use ex32_concurrent_dag_executor::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tokio::time::{sleep, Duration};

fn mk_task<F, Fut>(id: &str, deps: &[&str], f: F) -> Task<&'static str>
where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: std::future::Future<Output = Result<(), &'static str>> + Send + 'static,
{
    Task {
        id: id.into(),
        deps: deps.iter().map(|s| (*s).to_string()).collect(),
        run: Box::new(move || Box::pin(f())),
    }
}

#[tokio::test]
async fn test_dag_cycle_dynamic_order_and_fail_fast() {
    let err = run_dag(
        vec![
            mk_task("A", &["B"], || async { Ok(()) }),
            mk_task("B", &["A"], || async { Ok(()) }),
        ],
        2,
    )
    .await
    .unwrap_err();
    assert_eq!(err, DagError::CycleDetected);

    let order = Arc::new(Mutex::new(Vec::new()));
    let active = Arc::new(AtomicUsize::new(0));
    let max_active = Arc::new(AtomicUsize::new(0));

    let record_start = {
        let active = active.clone();
        let max_active = max_active.clone();
        move || {
            let c = active.fetch_add(1, Ordering::SeqCst) + 1;
            max_active.fetch_max(c, Ordering::SeqCst);
        }
    };

    let (o1, o2, o3) = (order.clone(), order.clone(), order.clone());
    let (a1, a2, a3) = (active.clone(), active.clone(), active.clone());
    let (s1, s2, s3) = (record_start.clone(), record_start.clone(), record_start);

    run_dag(
        vec![
            mk_task("fast", &[], move || async move {
                s1();
                sleep(Duration::from_millis(5)).await;
                o1.lock().unwrap().push("fast");
                a1.fetch_sub(1, Ordering::SeqCst);
                Ok(())
            }),
            mk_task("after_fast", &["fast"], move || async move {
                s2();
                sleep(Duration::from_millis(5)).await;
                o2.lock().unwrap().push("after_fast");
                a2.fetch_sub(1, Ordering::SeqCst);
                Ok(())
            }),
            mk_task("slow", &[], move || async move {
                s3();
                sleep(Duration::from_millis(60)).await;
                o3.lock().unwrap().push("slow");
                a3.fetch_sub(1, Ordering::SeqCst);
                Ok(())
            }),
        ],
        2,
    )
    .await
    .unwrap();

    assert!(max_active.load(Ordering::SeqCst) <= 2);
    assert_eq!(*order.lock().unwrap(), vec!["fast", "after_fast", "slow"]);

    let err = run_dag(
        vec![
            mk_task("boom", &[], || async {
                sleep(Duration::from_millis(10)).await;
                Err("kaboom")
            }),
            mk_task("slow_peer", &[], || async {
                sleep(Duration::from_secs(5)).await;
                Ok(())
            }),
        ],
        2,
    )
    .await
    .unwrap_err();
    assert_eq!(err, DagError::TaskFailed("kaboom"));
}
