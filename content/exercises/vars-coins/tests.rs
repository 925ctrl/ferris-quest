#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_all_chests() {
        assert_eq!(collect_coins(), 35);
    }
}
