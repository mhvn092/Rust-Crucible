use ex14_pin_and_self_referential_basics::*;

#[test]
fn test_pinned_self_referential_struct() {
    let pinned = SelfRef::new("pinned-in-place");
    // Moving the `Pin<Box<SelfRef>>` wrapper moves ONLY the Box pointer, NOT the heap SelfRef!
    let moved_box = pinned;
    assert_eq!(moved_box.data(), "pinned-in-place");
    assert_eq!(moved_box.via_self_ptr(), "pinned-in-place");
}
