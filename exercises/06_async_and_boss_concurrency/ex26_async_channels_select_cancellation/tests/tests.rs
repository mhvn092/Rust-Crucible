use ex26_async_channels_select_cancellation::*;
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

#[tokio::test]
async fn test_select_cancel_safety_zero_lost_items() {
    let (tx_a, rx_a) = mpsc::channel(16);
    let (tx_b, rx_b) = mpsc::channel(16);

    tokio::spawn(async move {
        for i in 0..10 {
            tx_a.send(i).await.unwrap();
            sleep(Duration::from_millis(3)).await;
        }
    });
    tokio::spawn(async move {
        for i in 100..110 {
            tx_b.send(i).await.unwrap();
            sleep(Duration::from_millis(5)).await;
        }
    });

    let batches = collect_batches_cancel_safe(rx_a, rx_b, 4, Duration::from_millis(7)).await;
    let total: usize = batches.iter().map(|b| b.len()).sum();
    assert_eq!(total, 20, "lost items due to select cancellation!");
    assert!(batches.iter().all(|b| !b.is_empty() && b.len() <= 4));
}
