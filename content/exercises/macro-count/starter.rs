/// How many tokens it receives; usable in a `const`.
#[macro_export]
macro_rules! count {
    () => {
        0usize
    };
    ($head:tt $($rest:tt)*) => {
        // Your code here: count the rest too
        1usize
    };
}

/// The largest of one or more expressions, each evaluated once.
#[macro_export]
macro_rules! max_all {
    ($x:expr) => {
        $x
    };
    ($x:expr, $($rest:expr),+) => {{
        // Your code here
        let _ = ($x, $($rest),+);
        todo!("find the largest value")
    }};
}
