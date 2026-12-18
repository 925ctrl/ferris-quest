#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn rect_area() {
        let r = Rect { width: 2.0, height: 3.0 };
        assert!(close(r.area(), 6.0));
        assert_eq!(r.name(), "rect");
    }

    #[test]
    fn circle_area() {
        let c = Circle { radius: 1.0 };
        assert!(close(c.area(), std::f64::consts::PI));
        assert_eq!(c.name(), "circle");
    }

    #[test]
    fn square_area() {
        let s = Square(4.0);
        assert!(close(s.area(), 16.0));
        assert_eq!(s.name(), "square");
    }
}
