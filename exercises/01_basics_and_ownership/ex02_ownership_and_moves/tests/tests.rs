use ex02_ownership_and_moves::*;

#[test]
fn test_copy_and_moves() {
    let p = Point { x: 2, y: 3 };
    let moved = translate(p, 5, -1);
    assert_eq!(p, Point { x: 2, y: 3 }); // still usable because Point is Copy!
    assert_eq!(moved, Point { x: 7, y: 2 });

    let s = String::from("rust");
    let (s, len) = append_and_return(s, "-crucible");
    assert_eq!(s, "rust-crucible");
    assert_eq!(len, 13);

    let out = consume_and_uppercase(vec!["hi".into(), "".into(), "go".into()]);
    assert_eq!(out, vec!["HI", "GO"]);
}
