pub struct Steps {
    current: u64,
    end: u64,
    step: u64,
}

impl Steps {
    pub fn new(start: u64, end: u64, step: u64) -> Self {
        Steps { current: start, end, step }
    }
}

impl Iterator for Steps {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        // Your code here
        todo!("from {} to {} by {}", self.current, self.end, self.step)
    }
}

pub struct Fib {
    a: u64,
    b: u64,
}

impl Fib {
    pub fn new() -> Self {
        Fib { a: 0, b: 1 }
    }
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        // Your code here
        todo!("after {} and {}", self.a, self.b)
    }
}
