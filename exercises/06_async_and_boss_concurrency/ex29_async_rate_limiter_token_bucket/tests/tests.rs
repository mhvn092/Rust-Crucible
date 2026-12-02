use ex29_async_rate_limiter_token_bucket::*;
use std::sync::Arc;
use tokio::time::{advance, timeout, Duration};

#[tokio::test(start_paused = true)]
async fn test_async_rate_limiter_and_drop_refund() {
    let lim = Arc::new(RateLimiter::new(10.0, 2, Arc::new(TokioClock)));
    assert!(lim.try_acquire(2));
    assert!(!lim.try_acquire(1));

    // Timeout after 50ms when 200ms is needed -> future drops and MUST refund 2 tokens!
    let res = timeout(Duration::from_millis(50), lim.acquire(2)).await;
    assert!(res.is_err());

    // Advance 200ms (2 tokens refilled). Without refund, tokens would be < 2!
    advance(Duration::from_millis(200)).await;
    assert!(lim.try_acquire(2), "dropped acquire() leaked reserved tokens!");

    assert_eq!(lim.acquire(3).await, Err(LimitError::ExceedsBurst));
}
