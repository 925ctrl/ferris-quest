#[cfg(test)]
mod tests {
    use std::cell::Cell;

    #[test]
    fn squares_numbers() {
        assert_eq!(square!(4), 16);
        assert_eq!(square!(-3), 9);
    }

    #[test]
    fn squares_whole_expression() {
        assert_eq!(square!(1 + 2), 9);
    }

    #[test]
    fn evaluates_once() {
        let calls = Cell::new(0);
        let next = || {
            calls.set(calls.get() + 1);
            calls.get()
        };
        assert_eq!(square!(next()), 1);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn max_one_or_two() {
        assert_eq!(max!(7), 7);
        assert_eq!(max!(2, 9), 9);
        assert_eq!(max!(9, 2), 9);
    }

    #[test]
    fn max_evaluates_once() {
        let calls = Cell::new(0);
        let next = || {
            calls.set(calls.get() + 1);
            calls.get() * 10
        };
        assert_eq!(max!(next(), next()), 20);
        assert_eq!(calls.get(), 2);
    }
}
