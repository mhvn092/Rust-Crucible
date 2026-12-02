use ex06_collections_and_hashmaps::*;
use std::collections::HashMap;

#[test]
fn test_collections_and_entry_api() {
    let counts = word_counts("rust go rust  crab\nrust");
    assert_eq!(counts.get("rust"), Some(&3));
    assert_eq!(counts.get("crab"), Some(&1));

    let grouped = group_by_category(&[("z", "1"), ("a", "2"), ("z", "3")]);
    let keys: Vec<_> = grouped.keys().cloned().collect();
    assert_eq!(keys, vec!["a", "z"]);
    assert_eq!(grouped["z"], vec!["1", "3"]);

    let mut m = HashMap::new();
    assert_eq!(upsert_increment(&mut m, "hits", 5, 10), 10);
    assert_eq!(upsert_increment(&mut m, "hits", 5, 10), 15);
}
