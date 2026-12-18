#[cfg(test)]
mod tests {
    use super::*;

    fn song(title: &str, seconds: u32) -> Rc<Song> {
        Rc::new(Song { title: title.to_string(), seconds })
    }

    #[test]
    fn starts_empty() {
        let p = Playlist::new("calm");
        assert_eq!(p.total_seconds(), 0);
        assert!(p.titles().is_empty());
    }

    #[test]
    fn adds_songs() {
        let mut p = Playlist::new("calm");
        p.add(&song("Rain", 180));
        p.add(&song("Reeds", 200));
        assert_eq!(p.total_seconds(), 380);
        assert_eq!(p.titles(), vec!["Rain", "Reeds"]);
    }

    #[test]
    fn shares_songs() {
        let rain = song("Rain", 180);
        let mut calm = Playlist::new("calm");
        let mut night = Playlist::new("night");
        calm.add(&rain);
        night.add(&rain);
        assert_eq!(owners(&rain), 3);
        assert_eq!(calm.total_seconds() + night.total_seconds(), 360);
    }

    #[test]
    fn drop_releases_owner() {
        let rain = song("Rain", 180);
        let mut calm = Playlist::new("calm");
        calm.add(&rain);
        {
            let mut night = Playlist::new("night");
            night.add(&rain);
            assert_eq!(owners(&rain), 3);
        }
        assert_eq!(owners(&rain), 2);
        assert_eq!(calm.titles(), vec!["Rain"]);
    }
}
