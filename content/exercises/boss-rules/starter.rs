pub struct Rules {
    rules: Vec<(String, Box<dyn Fn(u32) -> bool>)>,
}

impl Rules {
    pub fn new() -> Self {
        Rules { rules: Vec::new() }
    }

    // Your code here: add, broken and passes.
    // add takes `rule: impl Fn(u32) -> bool + 'static`.
}

// Your code here: at_most, at_least and load.
