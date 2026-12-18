// Old code: it compiles on its own, but clippy complains and the tests cannot call it.

pub fn average(scores: &Vec<u32>) -> Option<f64> {
    if scores.len() == 0 {
        return None;
    }
    let mut total = 0;
    for i in 0..scores.len() {
        total = total + scores[i];
    }
    return Some(total as f64 / scores.len() as f64);
}

/// How many scores reach at least `min`.
pub fn passed(scores: &Vec<u32>, min: u32) -> usize {
    let mut count = 0;
    for i in 0..scores.len() {
        if scores[i] > min {
            count = count + 1;
        }
    }
    return count;
}

pub fn best(scores: &Vec<u32>) -> Option<u32> {
    if scores.len() == 0 {
        return None;
    }
    let mut top = scores[0];
    for i in 0..scores.len() {
        if scores[i] > top {
            top = scores[i];
        }
    }
    return Some(top);
}

pub fn shout(name: &String) -> String {
    let mut loud = name.to_uppercase();
    loud.push('!');
    return loud;
}
