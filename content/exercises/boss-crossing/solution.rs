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
        write!(f, "exhausted at step {}: needed {}, had {}", self.step, self.needed, self.left)
    }
}

impl Error for Exhausted {}

/// The energy left after walking the whole route.
pub fn cross(route: &str, energy: u32) -> Result<u32, Box<dyn Error>> {
    let mut energy = energy;
    let steps: Vec<&str> = route
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    for (i, step) in steps.into_iter().enumerate() {
        if let Some(n) = step.strip_prefix("rest ") {
            energy += n.trim().parse::<u32>()?;
            continue;
        }
        let cost = match step {
            "rock" => 1,
            "mud" => 3,
            "water" => 5,
            other => return Err(format!("unknown terrain: {other}").into()),
        };
        if cost > energy {
            return Err(Box::new(Exhausted { step: i + 1, needed: cost, left: energy }));
        }
        energy -= cost;
    }
    Ok(energy)
}

/// The route that leaves the most energy: (position, energy left).
pub fn best_route(routes: &[&str], energy: u32) -> Option<(usize, u32)> {
    let mut best: Option<(usize, u32)> = None;
    for (i, route) in routes.iter().enumerate() {
        if let Ok(left) = cross(route, energy) {
            match best {
                Some((_, top)) if top >= left => {}
                _ => best = Some((i, left)),
            }
        }
    }
    best
}
