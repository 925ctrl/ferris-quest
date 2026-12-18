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
        // Your code here
        todo!("add {} to {}", song.title, self.name)
    }

    pub fn total_seconds(&self) -> u32 {
        // Your code here
        todo!("add up {} songs", self.songs.len())
    }

    pub fn titles(&self) -> Vec<String> {
        // Your code here
        todo!("list {} songs", self.songs.len())
    }
}

/// How many owners `song` has.
pub fn owners(song: &Rc<Song>) -> usize {
    // Your code here
    todo!("count the owners of {}", song.title)
}
