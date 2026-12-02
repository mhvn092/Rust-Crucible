use ex03_borrowing_and_slices::*;

#[test]
fn test_borrowing_and_nll() {
    assert_eq!(longest_word(&[]), None);
    assert_eq!(longest_word(&["go", "rust", "crab"]), Some("rust"));

    let mut xs = vec![-2, 0, 3, 5];
    assert_eq!(double_positives(&mut xs), 2);
    assert_eq!(xs, vec![-2, 0, 6, 10]);

    replace_first_zero_or_push(&mut xs, 99);
    assert_eq!(xs, vec![-2, 99, 6, 10]);
    replace_first_zero_or_push(&mut xs, 77);
    assert_eq!(xs, vec![-2, 99, 6, 10, 77]);
}
