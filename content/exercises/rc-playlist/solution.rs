use std::rc::Rc;

#[derive(Debug, PartialEq)]
pub struct Song {
    pub title: String,
    pub seconds: u32,
}

pub struct Playlist {
    pub name: String,
    songs: Vec<Rc<Song>>,
}

impl Playlist {
    pub fn new(name: &str) -> Self {
        Playlist { name: name.to_string(), songs: Vec::new() }
    }

    /// Adds one more owner of `song`, without copying it.
    pub fn add(&mut self, song: &Rc<Song>) {
        self.songs.push(Rc::clone(song));
    }

    pub fn total_seconds(&self) -> u32 {
        self.songs.iter().map(|s| s.seconds).sum()
    }

    pub fn titles(&self) -> Vec<String> {
        self.songs.iter().map(|s| s.title.clone()).collect()
    }
}

/// How many owners `song` has.
pub fn owners(song: &Rc<Song>) -> usize {
    Rc::strong_count(song)
}
