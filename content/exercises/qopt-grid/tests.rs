#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Vec<Vec<u32>> {
        vec![vec![1, 2, 3], vec![4, 5, 6]]
    }

    #[test]
    fn reads_cell() {
        assert_eq!(cell(&grid(), 1, 2), Some(6));
    }

    #[test]
    fn row_off_map() {
        assert_eq!(cell(&grid(), 5, 0), None);
    }

    #[test]
    fn column_off_map() {
        assert_eq!(cell(&grid(), 0, 3), None);
    }

    #[test]
    fn adds_step() {
        assert_eq!(step_cost(&grid(), (0, 0), (1, 1)), Some(6));
    }

    #[test]
    fn step_off_map() {
        assert_eq!(step_cost(&grid(), (0, 0), (2, 0)), None);
    }
}
