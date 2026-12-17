#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plants_crop() {
        let corn = plant("Maíz", 5);
        assert_eq!(corn.name, "Maíz");
        assert_eq!(corn.days_left, 5);
    }

    #[test]
    fn water_one_day() {
        let mut corn = plant("Maíz", 5);
        water(&mut corn);
        assert_eq!(corn.days_left, 4);
    }

    #[test]
    fn water_never_below_zero() {
        let mut corn = plant("Maíz", 0);
        water(&mut corn);
        assert_eq!(corn.days_left, 0);
    }
}
