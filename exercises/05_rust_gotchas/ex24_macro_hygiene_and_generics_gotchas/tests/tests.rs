use ex24_macro_hygiene_and_generics_gotchas::*;
use std::collections::HashMap;

#[test]
fn test_macro_and_turbofish() {
    let empty: HashMap<&str, i32> = kv_map!();
    assert!(empty.is_empty());

    let m = kv_map! {
        "one" => 1,
        "two" => 2,
    };
    assert_eq!(m.get("one"), Some(&1));
    assert_eq!(m.get("two"), Some(&2));

    let nums = parse_all::<i64>(&[" 10", "-5 ", "42"]).unwrap();
    assert_eq!(nums, vec![10, -5, 42]);
}
