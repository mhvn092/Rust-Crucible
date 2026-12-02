use ex07_traits_and_generics::*;

#[test]
fn test_traits_dispatch_and_generics() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Rect { w: 3.0, h: 4.0 }),
        Box::new(Circle { r: 1.0 }),
    ];
    let tot = total_area(&shapes);
    assert!((tot - (12.0 + std::f64::consts::PI)).abs() < 1e-6);

    assert_eq!(max_item::<i32>(&[]), None);
    assert_eq!(max_item(&[3, 9, 2, 7]), Some(&9));

    assert!(starts_with_ci(String::from("RustCrucible"), "rust"));
    assert!(!starts_with_ci("go", "rust"));
}
