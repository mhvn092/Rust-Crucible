use ex10_closures_hrtb_and_cow::*;
use std::borrow::Cow;

#[test]
fn test_cow_zero_alloc_and_hrtb() {
    let clean = slugify_spaces("already-clean");
    assert!(matches!(clean, Cow::Borrowed("already-clean")));

    let dirty = slugify_spaces("hello rust world");
    assert!(matches!(dirty, Cow::Owned(_)));
    assert_eq!(dirty.as_ref(), "hello_rust_world");

    let out = transform_local("  [gopher]  ", |s| s.trim());
    assert_eq!(out, "[gopher]");
}
