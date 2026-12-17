#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_of_plot() {
        assert_eq!(area(&Plot(4, 3)), 12);
    }

    #[test]
    fn fence_of_plot() {
        assert_eq!(fence(&Plot(4, 3)), 14);
    }

    #[test]
    fn square_plot() {
        let plot = Plot(5, 5);
        assert_eq!(area(&plot), 25);
        assert_eq!(fence(&plot), 20);
    }
}
