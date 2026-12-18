#[cfg(test)]
mod tests {
    use super::*;

    fn fish(kind: &str, weight: f64) -> Fish {
        Fish { kind: kind.to_string(), weight }
    }

    fn catch() -> Vec<Fish> {
        vec![fish("trout", 1.5), fish("carp", 3.5), fish("eel", 0.5)]
    }

    #[test]
    fn totals_weight() {
        assert_eq!(total_weight(&catch()), 5.5);
        assert_eq!(total_weight(&[]), 0.0);
    }

    #[test]
    fn finds_heaviest() {
        let c = catch();
        assert_eq!(heaviest(&c), Some(&fish("carp", 3.5)));
        assert_eq!(heaviest(&[]), None);
    }

    #[test]
    fn splits_keepers() {
        let (keep, release) = split_keepers(&catch(), 1.5);
        assert_eq!(keep, vec![fish("trout", 1.5), fish("carp", 3.5)]);
        assert_eq!(release, vec![fish("eel", 0.5)]);
    }

    #[test]
    fn summarizes() {
        assert_eq!(summary(&catch()), "trout, carp, eel");
        assert_eq!(summary(&[]), "");
    }
}
