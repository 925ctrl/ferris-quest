use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub struct Exhausted {
    /// Position of the step, counting from 1.
    pub step: usize,
    pub needed: u32,
    pub left: u32,
}

impl fmt::Display for Exhausted {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Your code here
        write!(f, "{self:?}")
    }
}

// Your code here: implement the Error trait for Exhausted

/// The energy left after walking the whole route.
pub fn cross(route: &str, energy: u32) -> Result<u32, Box<dyn Error>> {
    // Your code here
    todo!("cross {route} with {energy} energy")
}

/// The route that leaves the most energy: (position, energy left).
pub fn best_route(routes: &[&str], energy: u32) -> Option<(usize, u32)> {
    // Your code here
    todo!("compare {} routes with {energy} energy", routes.len())
}
