/// `f(f(x))`.
pub fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}

/// A closure that adds `n`.
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

/// Calls `f` `n` times.
pub fn call_n_times<F: FnMut()>(n: u32, mut f: F) {
    for _ in 0..n {
        f();
    }
}

/// A closure that does `g(f(x))`.
pub fn compose<F, G>(f: F, g: G) -> impl Fn(i32) -> i32
where
    F: Fn(i32) -> i32,
    G: Fn(i32) -> i32,
{
    move |x| g(f(x))
}
