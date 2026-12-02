use ex21_panic_safety_and_unwind::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn test_unwind_safety_restores_vec_on_panic() {
    let mut bag = Bag::new(vec![1, 2, 3]);
    let res = catch_unwind(AssertUnwindSafe(|| {
        bag.with_items_unwind_safe(|v| {
            v.push(4);
            panic!("user callback panicked!");
        });
    }));
    assert!(res.is_err());
    assert_eq!(bag.items(), &[1, 2, 3, 4], "bag items were lost on unwind!");
}
