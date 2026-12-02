use ex31_actor_supervisor_and_graceful_stop::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::time::{sleep, Duration};

#[tokio::test]
async fn test_actor_supervisor_restarts_and_exhaustion() {
    let ok_count = Arc::new(AtomicUsize::new(0));
    let ok_c = ok_count.clone();

    let sup = Supervisor::start(
        8,
        RestartPolicy {
            max_restarts: 2,
            within: Duration::from_secs(1),
        },
        move |msg: &'static str| {
            if msg == "poison" {
                panic!("poison message!");
            }
            ok_c.fetch_add(1, Ordering::SeqCst);
        },
    );

    sup.send("a").await.unwrap();
    sup.send("poison").await.unwrap();
    sup.send("b").await.unwrap();
    sup.send("poison").await.unwrap();
    sup.send("c").await.unwrap();
    sup.stop().await;

    assert_eq!(ok_count.load(Ordering::SeqCst), 3);
    assert_eq!(sup.restarts(), 2);
    assert_eq!(sup.state(), ActorState::Stopped);

    let sup2 = Supervisor::start(
        8,
        RestartPolicy {
            max_restarts: 1,
            within: Duration::from_secs(1),
        },
        |_: i32| panic!("always fails"),
    );
    let _ = sup2.send(1).await;
    let _ = sup2.send(2).await;
    for _ in 0..40 {
        if sup2.state() == ActorState::Exhausted {
            break;
        }
        sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(sup2.state(), ActorState::Exhausted);
    assert_eq!(sup2.send(3).await, Err(SendError::Stopped));
}
