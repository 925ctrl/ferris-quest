#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raises_level() {
        let mut level = 4;
        let mut title = String::from("Aprendiz");
        level_up(&mut level, &mut title);
        assert_eq!(level, 5);
    }

    #[test]
    fn adds_star() {
        let mut level = 4;
        let mut title = String::from("Aprendiz");
        level_up(&mut level, &mut title);
        assert_eq!(title, "Aprendiz★");
    }

    #[test]
    fn twice() {
        let mut level = 1;
        let mut title = String::from("Novato");
        level_up(&mut level, &mut title);
        level_up(&mut level, &mut title);
        assert_eq!(level, 3);
        assert_eq!(title, "Novato★★");
    }
}
