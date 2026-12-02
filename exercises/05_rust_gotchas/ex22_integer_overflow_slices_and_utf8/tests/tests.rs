use ex22_integer_overflow_slices_and_utf8::*;

#[test]
fn test_utf8_truncate_and_no_underflow() {
    assert_eq!(truncate_utf8("Go🚀!", 4), "Go");
    assert_eq!(truncate_utf8("Go🚀!", 6), "Go🚀");
    assert_eq!(truncate_utf8("Go🚀!", 100), "Go🚀!");
    assert_eq!(truncate_utf8("🚀", 1), "");

    assert_eq!(count_increasing_pairs(&[]), 0);
    assert_eq!(count_increasing_pairs(&[5]), 0);
    assert_eq!(count_increasing_pairs(&[1, 3, 2, 4, 5]), 3);
}
