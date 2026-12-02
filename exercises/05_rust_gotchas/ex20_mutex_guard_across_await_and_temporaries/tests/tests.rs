use ex20_mutex_guard_across_await_and_temporaries::*;
use std::collections::HashMap;
use std::sync::Mutex;

#[test]
fn test_no_temporary_guard_deadlock() {
    let m = Mutex::new(HashMap::from([(String::from("k"), 10)]));
    assert_eq!(increment_if_present(&m, "k"), Some(11));
    assert_eq!(m.lock().unwrap().get("k"), Some(&11));
    assert_eq!(increment_if_present(&m, "missing"), None);
}
