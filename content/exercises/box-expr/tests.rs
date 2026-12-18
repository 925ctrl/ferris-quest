#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Expr {
        add(num(1), mul(num(2), num(3)))
    }

    #[test]
    fn evaluates() {
        assert_eq!(eval(&sample()), 7);
        assert_eq!(eval(&mul(neg(add(num(2), num(3))), num(4))), -20);
    }

    #[test]
    fn shows_with_parentheses() {
        assert_eq!(show(&sample()), "(1 + (2 * 3))");
    }

    #[test]
    fn shows_negation() {
        assert_eq!(show(&neg(num(5))), "-5");
        assert_eq!(show(&neg(add(num(1), num(2)))), "-(1 + 2)");
    }

    #[test]
    fn measures_depth() {
        assert_eq!(depth(&num(9)), 1);
        assert_eq!(depth(&sample()), 3);
    }
}
