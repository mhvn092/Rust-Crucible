use ex16_arc_mutex_rwlock_deadlocks::*;
use std::sync::Arc;
use std::thread;

#[test]
fn test_deadlock_free_transfers() {
    let a = Arc::new(Account::new(1, 1000));
    let b = Arc::new(Account::new(2, 1000));

    let mut handles = Vec::new();
    for _ in 0..8 {
        let (a1, b1) = (a.clone(), b.clone());
        handles.push(thread::spawn(move || {
            for _ in 0..200 {
                assert!(transfer(&a1, &b1, 1));
                assert!(transfer(&b1, &a1, 1));
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    assert!(transfer(&a, &a, 50)); // self-transfer must not deadlock
    assert_eq!(*a.balance.lock().unwrap() + *b.balance.lock().unwrap(), 2000);
}
