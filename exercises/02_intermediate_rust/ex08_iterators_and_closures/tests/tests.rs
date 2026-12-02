use ex08_iterators_and_closures::*;

#[test]
fn test_fibonacci_and_closures() {
    let fibs: Vec<u64> = Fibonacci::new().take(8).collect();
    assert_eq!(fibs, vec![0, 1, 1, 2, 3, 5, 8, 13]);

    let diffs = map_pairs(&[10, 13, 20, 19], |a, b| b - a);
    assert_eq!(diffs, vec![3, 7, -1]);

    let mut calls = 0;
    let res = fold_steps(4, || vec![99], |v, i| {
        calls += 1;
        v.push(i);
    });
    assert_eq!(calls, 4);
    assert_eq!(res, vec![99, 0, 1, 2, 3]);
}
