pub struct Rules {
    rules: Vec<(String, Box<dyn Fn(u32) -> bool>)>,
}

impl Rules {
    pub fn new() -> Self {
        Rules { rules: Vec::new() }
    }

    /// Stores `rule` under `name`.
    pub fn add(&mut self, name: &str, rule: impl Fn(u32) -> bool + 'static) {
        self.rules.push((name.to_string(), Box::new(rule)));
    }

    /// The names of the rules that `weight` breaks, in order.
    pub fn broken(&self, weight: u32) -> Vec<String> {
        self.rules
            .iter()
            .filter(|(_, rule)| !rule(weight))
            .map(|(name, _)| name.clone())
            .collect()
    }

    pub fn passes(&self, weight: u32) -> bool {
        self.rules.iter().all(|(_, rule)| rule(weight))
    }
}

pub fn at_most(limit: u32) -> impl Fn(u32) -> bool {
    move |w| w <= limit
}

pub fn at_least(limit: u32) -> impl Fn(u32) -> bool {
    move |w| w >= limit
}

/// (accepted, rejected), in order.
pub fn load(rules: &Rules, cargo: &[u32]) -> (Vec<u32>, Vec<u32>) {
    cargo.iter().partition(|&&w| rules.passes(w))
}
