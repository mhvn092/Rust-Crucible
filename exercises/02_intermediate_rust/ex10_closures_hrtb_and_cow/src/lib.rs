//! Exercise 10: Higher-Ranked Trait Bounds (`for<'a>`) & Zero-Allocation `Cow<'a, str>`

use std::borrow::Cow;

/// Replace spaces with `'_'` WITHOUT allocating a `String` if `input` contains no spaces!
/// Return `Cow::Borrowed(input)` when clean, `Cow::Owned(String)` when modified.
pub fn slugify_spaces(input: &str) -> Cow<'_, str> {
    // TODO: check if input contains ' '; if not, return Cow::Borrowed(input)
    let _ = input;
    todo!()
}

/// Apply a closure `f` that works for ANY short-lived borrow (`for<'a> Fn(&'a str) -> &'a str`)
/// to a locally constructed `String`, returning the owned `String` result.
pub fn transform_local<F>(seed: &str, f: F) -> String
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    // TODO: build a local String, pass &local into `f`, convert returned &str to String
    let _ = (seed, f);
    todo!()
}
