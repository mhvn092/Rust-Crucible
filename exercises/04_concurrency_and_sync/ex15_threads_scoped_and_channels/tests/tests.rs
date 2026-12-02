use ex15_threads_scoped_and_channels::*;

#[test]
fn test_scoped_threads_and_mpsc() {
    let mut xs = vec![1, 2, 3, 4, 5, 6, 7];
    parallel_square(&mut xs, 3);
    assert_eq!(xs, vec![1, 4, 9, 16, 25, 36, 49]);

    let out = fan_out_compute(vec![2, 3, 4, 5], 2, |x| x * 10);
    assert_eq!(out, vec![20, 30, 40, 50]);
}
