use std::sync::mpsc;
use std::thread;

/// Each scout reports `(area, total sightings)` from its own thread; sorted by area.
pub fn scout_reports(scouts: Vec<(String, Vec<u32>)>) -> Vec<(String, u32)> {
    let (tx, rx) = mpsc::channel();
    for (area, sightings) in scouts {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send((area, sightings.iter().sum())).unwrap();
        });
    }
    drop(tx);
    let mut reports: Vec<(String, u32)> = rx.iter().collect();
    reports.sort();
    reports
}

/// A messenger thread uppercases every word it receives and sends it back.
pub fn relay(words: Vec<String>) -> Vec<String> {
    let (to_tx, to_rx) = mpsc::channel::<String>();
    let (back_tx, back_rx) = mpsc::channel();
    thread::spawn(move || {
        for word in to_rx {
            back_tx.send(word.to_uppercase()).unwrap();
        }
    });
    for word in words {
        to_tx.send(word).unwrap();
    }
    drop(to_tx);
    back_rx.iter().collect()
}
