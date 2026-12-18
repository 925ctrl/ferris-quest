/// `x * x`, evaluating `x` only once.
#[macro_export]
macro_rules! square {
    ($x:expr) => {
        // Your code here: this version evaluates `$x` twice
        $x * $x
    };
}

/// The larger of one or two values, each evaluated once.
#[macro_export]
macro_rules! max {
    ($a:expr) => {
        $a
    };
    ($a:expr, $b:expr) => {{
        // Your code here
        let _ = ($a, $b);
        todo!("return the larger value")
    }};
}
