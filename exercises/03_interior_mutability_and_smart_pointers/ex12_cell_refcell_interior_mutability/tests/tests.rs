use ex12_cell_refcell_interior_mutability::*;
use std::cell::RefCell;

#[test]
fn test_cell_and_refcell_no_borrow_panic() {
    let cl = CachedLen::new("rust");
    assert_eq!(cl.len(), 4);
    cl.push("-2024");
    assert_eq!(cl.len(), 9);
    assert!(!cl.is_empty());

    let v = RefCell::new(vec![3, 1, 7]);
    assert_eq!(push_next_max(&v), 8);
    assert_eq!(*v.borrow(), vec![3, 1, 7, 8]);
}
