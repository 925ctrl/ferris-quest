/// How many tokens it receives; usable in a `const`.
#[macro_export]
macro_rules! count {
    () => {
        0usize
    };
    ($head:tt $($rest:tt)*) => {
        1usize + count!($($rest)*)
    };
}

/// The largest of one or more expressions, each evaluated once.
#[macro_export]
macro_rules! max_all {
    ($x:expr) => {
        $x
    };
    ($x:expr, $($rest:expr),+) => {{
        let first = $x;
        let rest = max_all!($($rest),+);
        if first > rest { first } else { rest }
    }};
}
