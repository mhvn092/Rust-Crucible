//! Exercise 06: `HashMap` Entry API, `BTreeMap`, `HashSet` & Avoiding Double Lookups

use std::collections::{BTreeMap, HashMap};

/// Count frequencies of each whitespace-separated word using `entry().or_insert(0)`.
pub fn word_counts(text: &str) -> HashMap<String, usize> {
    // TODO: split_whitespace and use map.entry(...).or_insert(0)
    todo!()
}

/// Group `(category, item)` pairs into a `BTreeMap<String, Vec<String>>`
/// preserving insertion order per category (sorted categories via BTreeMap).
pub fn group_by_category(pairs: &[(&str, &str)]) -> BTreeMap<String, Vec<String>> {
    // TODO: use entry(cat.to_string()).or_default().push(item.to_string())
    todo!()
}

/// Increment `key` in `map` by `delta`, OR insert `default` if absent (do NOT double-lookup!).
/// Returns the new value stored under `key`.
pub fn upsert_increment(map: &mut HashMap<String, i64>, key: &str, delta: i64, default: i64) -> i64 {
    // TODO: use map.entry(key.to_owned()).and_modify(|v| *v += delta).or_insert(default)
    let _ = (map, key, delta, default);
    todo!()
}
