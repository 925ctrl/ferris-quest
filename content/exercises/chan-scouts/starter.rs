use std::sync::mpsc;
use std::thread;

/// Each scout reports `(area, total sightings)` from its own thread; sorted by area.
pub fn scout_reports(scouts: Vec<(String, Vec<u32>)>) -> Vec<(String, u32)> {
    // Your code here
    let (_tx, _rx) = mpsc::channel::<(String, u32)>();
    todo!("reports from {scouts:?} on {:?}", thread::current().id())
}

/// A messenger thread uppercases every word it receives and sends it back.
pub fn relay(words: Vec<String>) -> Vec<String> {
    // Your code here
    todo!("relay {words:?}")
}
