//! Exercise 24: Declarative `macro_rules!` Hygiene, Trailing Commas & Turbofish

/// Build a `HashMap` literal supporting empty `kv_map!()` and optional trailing commas:
/// `kv_map! { "a" => 1, "b" => 2, }`
#[macro_export]
macro_rules! kv_map {
    // TODO: implement arms for empty and `$( $k:expr => $v:expr ),* $(,)?`
    () => {
        std::collections::HashMap::new()
    };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        // TODO: create mut map, insert pairs, and return map (remove `todo!()`)
        if true {
            todo!("implement kv_map! macro");
        }
        let mut _m = std::collections::HashMap::new();
        $( _m.insert($k, $v); )+
        _m
    }};
}

/// Parse a slice of string numbers into `Vec<T>` using turbofish (`s.trim().parse::<T>()`).
pub fn parse_all<T: std::str::FromStr>(items: &[&str]) -> Result<Vec<T>, T::Err> {
    // TODO: parse each trimmed item into T and collect into Result<Vec<T>, T::Err>
    let _ = items;
    todo!()
}
