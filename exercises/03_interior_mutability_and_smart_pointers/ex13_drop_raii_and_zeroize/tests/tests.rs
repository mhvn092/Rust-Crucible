use ex13_drop_raii_and_zeroize::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[test]
fn test_scope_guard_runs_and_dismiss() {
    let ran = Arc::new(AtomicBool::new(false));
    {
        let r = ran.clone();
        let _g = ScopeGuard::new(move || r.store(true, Ordering::SeqCst));
    }
    assert!(ran.load(Ordering::SeqCst));

    let ran2 = Arc::new(AtomicBool::new(false));
    {
        let r = ran2.clone();
        let g = ScopeGuard::new(move || r.store(true, Ordering::SeqCst));
        g.dismiss();
    }
    assert!(!ran2.load(Ordering::SeqCst));

    let sb = SecretBuf { data: vec![1, 2, 3, 4] };
    drop(sb);
}
