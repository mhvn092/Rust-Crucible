use ex25_futures_by_hand_wakers::*;
use std::thread;
use std::time::Duration;

#[tokio::test]
async fn test_hand_rolled_oneshot_future_and_drop_close() {
    let (tx, rx) = oneshot::<&'static str>();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(20));
        tx.send("woken!").unwrap();
    });
    assert_eq!(rx.await, Ok("woken!"));

    let (tx2, rx2) = oneshot::<i32>();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(15));
        drop(tx2); // must wake receiver with Err(RecvError)!
    });
    assert_eq!(rx2.await, Err(RecvError));
}
