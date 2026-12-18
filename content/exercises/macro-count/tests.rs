#[cfg(test)]
mod tests {
    use std::cell::Cell;

    #[test]
    fn counts_tokens() {
        assert_eq!(count!(a b c), 3);
        assert_eq!(count!(), 0);
    }

    #[test]
    fn counts_in_const() {
        const N: usize = count!(x y z w);
        assert_eq!(N, 4);
    }

    #[test]
    fn max_of_many() {
        assert_eq!(max_all!(3, 9, 2), 9);
        assert_eq!(max_all!(4), 4);
        assert_eq!(max_all!(1, 2, 3, 8, 5), 8);
    }

    #[test]
    fn max_evaluates_once() {
        let calls = Cell::new(0);
        let next = || {
            calls.set(calls.get() + 1);
            calls.get()
        };
        assert_eq!(max_all!(next(), next(), next()), 3);
        assert_eq!(calls.get(), 3);
    }
}
