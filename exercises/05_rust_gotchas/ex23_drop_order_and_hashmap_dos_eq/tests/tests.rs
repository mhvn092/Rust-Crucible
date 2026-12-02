use ex23_drop_order_and_hashmap_dos_eq::*;
use std::collections::HashMap;
use std::sync::Mutex;

#[test]
fn test_hash_eq_and_guard_binding() {
    let mut map = HashMap::new();
    map.insert(CaseInsensitiveKey("AuthToken".into()), 42);
    assert_eq!(map.get(&CaseInsensitiveKey("authtoken".into())), Some(&42));

    let mu = Mutex::new(0);
    assert!(verify_lock_held(&mu));
    assert_eq!(*mu.lock().unwrap(), 1);
}
