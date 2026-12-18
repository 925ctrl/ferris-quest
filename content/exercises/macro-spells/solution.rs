/// `x * x`, evaluating `x` only once.
#[macro_export]
macro_rules! square {
    ($x:expr) => {{
        let value = $x;
        value * value
    }};
}

/// The larger of one or two values, each evaluated once.
#[macro_export]
macro_rules! max {
    ($a:expr) => {
        $a
    };
    ($a:expr, $b:expr) => {{
        let a = $a;
        let b = $b;
        if a > b { a } else { b }
    }};
}
