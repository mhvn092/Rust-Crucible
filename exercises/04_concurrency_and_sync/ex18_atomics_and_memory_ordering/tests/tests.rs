use ex18_atomics_and_memory_ordering::*;
use std::sync::Arc;
use std::thread;

#[test]
fn test_atomic_max_concurrent() {
    let m = Arc::new(AtomicMax::new(0));
    let mut handles = Vec::new();
    for g in 0..10u64 {
        let mc = m.clone();
        handles.push(thread::spawn(move || {
            for i in 0..500u64 {
                mc.observe(g * 1000 + i);
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(m.load(), 9499);
}
