use ex17_condvar_and_barrier::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

#[test]
fn test_reusable_cyclic_barrier() {
    const PARTIES: usize = 5;
    const ROUNDS: usize = 6;
    let barrier = Arc::new(CyclicBarrier::new(PARTIES));
    let phase = Arc::new(AtomicUsize::new(0));

    let mut handles = Vec::new();
    for _ in 0..PARTIES {
        let b = barrier.clone();
        let p = phase.clone();
        handles.push(thread::spawn(move || {
            for r in 0..ROUNDS {
                assert_eq!(p.load(Ordering::SeqCst), r);
                let idx = b.wait();
                if idx == PARTIES - 1 {
                    p.fetch_add(1, Ordering::SeqCst);
                }
                b.wait();
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(phase.load(Ordering::SeqCst), ROUNDS);
}
