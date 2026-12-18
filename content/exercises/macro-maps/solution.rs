/// A `HashMap` with the given `key => value` pairs.
#[macro_export]
macro_rules! hashmap {
    ( $( $key:expr => $value:expr ),* $(,)? ) => {{
        #[allow(unused_mut)]
        let mut map = ::std::collections::HashMap::new();
        $(
            map.insert($key, $value);
        )*
        map
    }};
}

/// The sum of all the arguments; 0 with none.
#[macro_export]
macro_rules! sum {
    ( $( $n:expr ),* ) => {
        0 $( + $n )*
    };
}
