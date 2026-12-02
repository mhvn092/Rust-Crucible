use ex01_variables_immutability_shadowing::*;

#[test]
fn test_shadow_lengths_and_math() {
    assert_eq!(shadow_lengths("  hi "), (2, 5));
    assert_eq!(safe_add(10, 20), Some(30));
    assert_eq!(safe_add(u32::MAX, 1), None);
    assert_eq!(swap_pair(("left", 99)), (99, "left"));
    assert_eq!(saturating_sum(&[u32::MAX - 5, 10, 20]), u32::MAX);
}
