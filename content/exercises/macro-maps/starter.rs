/// A `HashMap` with the given `key => value` pairs.
#[macro_export]
macro_rules! hashmap {
    // Your code here: this rule only accepts a single pair
    ( $key:expr => $value:expr ) => {{
        let mut map = ::std::collections::HashMap::new();
        map.insert($key, $value);
        map
    }};
}

/// The sum of all the arguments; 0 with none.
#[macro_export]
macro_rules! sum {
    // Your code here: this rule only accepts two numbers
    ( $a:expr, $b:expr ) => {
        $a + $b
    };
}
