#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_treasure() {
        assert_eq!(treasure_name(), "Corona de oro");
    }
}
