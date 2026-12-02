//! Exercise 07: Traits, Generics, Static (`impl Trait`) vs Dynamic (`dyn Trait`) Dispatch

pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &'static str;
}

pub struct Rect {
    pub w: f64,
    pub h: f64,
}

pub struct Circle {
    pub r: f64,
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        // TODO: return w * h
        todo!()
    }
    fn name(&self) -> &'static str {
        "rect"
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        // TODO: return std::f64::consts::PI * r * r
        todo!()
    }
    fn name(&self) -> &'static str {
        "circle"
    }
}

/// Sum areas across heterogeneous heap-allocated trait objects `&[Box<dyn Shape>]`.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    // TODO: sum s.area()
    let _ = shapes;
    todo!()
}

/// Generic max using trait bounds (`T: Ord`). Return `None` if `slice` is empty.
pub fn max_item<T: Ord>(slice: &[T]) -> Option<&T> {
    // TODO: find reference to maximum item
    let _ = slice;
    todo!()
}

/// Accept any string-like type (`&str`, `String`, `Cow<str>`) via `AsRef<str>`
/// and return true if it starts with `prefix`.
pub fn starts_with_ci(s: impl AsRef<str>, prefix: impl AsRef<str>) -> bool {
    // TODO: case-insensitive prefix check without unnecessary allocations
    let _ = (s, prefix);
    todo!()
}
