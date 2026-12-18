#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_twice() {
        assert_eq!(apply_twice(|x| x + 3, 1), 7);
        assert_eq!(apply_twice(|x| x * x, 3), 81);
    }

    #[test]
    fn makes_adder() {
        let add_five = make_adder(5);
        assert_eq!(add_five(10), 15);
        assert_eq!(add_five(-5), 0);
    }

    #[test]
    fn calls_n_times() {
        let mut count = 0;
        call_n_times(4, || count += 1);
        assert_eq!(count, 4);
    }

    #[test]
    fn composes() {
        let f = compose(make_adder(1), |x| x * 10);
        assert_eq!(f(2), 30);
        assert_eq!(f(0), 10);
    }
}
