use ex09_lifetimes_and_borrow_splitting::*;

#[test]
fn test_independent_lifetimes_and_split_borrows() {
    let long = String::from("alpha:beta");
    let after: &str;
    {
        let short_delim = String::from(":");
        after = after_delim(&long, &short_delim).unwrap();
        // short_delim drops here — `after` MUST still be valid!
    }
    assert_eq!(after, "beta");

    let left_owned = String::from("left");
    let view_left: &str;
    {
        let right_owned = String::from("right");
        let pv = PairView::new(&left_owned, &right_owned);
        view_left = pv.take_left();
    }
    assert_eq!(view_left, "left");

    let mut xs = vec![10, 20, 30, 40];
    assert!(manual_swap(&mut xs, 1, 3));
    assert_eq!(xs, vec![10, 40, 30, 20]);
    assert!(!manual_swap(&mut xs, 0, 99));

    let mut dc = DualCounters {
        reads: vec![1],
        writes: vec![2],
    };
    let (r, w) = dc.parts_mut();
    r.push(10);
    w.push(20);
    assert_eq!(dc.reads, vec![1, 10]);
    assert_eq!(dc.writes, vec![2, 20]);
}
