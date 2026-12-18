#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_to_summer() {
        assert_eq!(Season::Spring.next(), Season::Summer);
    }

    #[test]
    fn winter_wraps() {
        assert_eq!(Season::Winter.next(), Season::Spring);
    }

    #[test]
    fn full_year() {
        let back = Season::Autumn.next().next().next().next();
        assert_eq!(back, Season::Autumn);
    }

    #[test]
    fn crops() {
        assert_eq!(Season::Spring.crop(), "fresas");
        assert_eq!(Season::Summer.crop(), "maíz");
        assert_eq!(Season::Autumn.crop(), "calabazas");
        assert_eq!(Season::Winter.crop(), "nada");
    }
}
