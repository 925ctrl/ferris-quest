/// A workspace member: its name and the names of its dependencies.
pub type Member<'a> = (&'a str, Vec<&'a str>);

/// The order in which Cargo would build the members.
pub fn build_order(members: &[Member]) -> Result<Vec<String>, String> {
    let is_member = |name: &str| members.iter().any(|(m, _)| *m == name);
    let mut built: Vec<String> = Vec::new();
    loop {
        let next = members.iter().find(|(name, deps)| {
            !built.iter().any(|b| b == name)
                && deps.iter().all(|d| built.iter().any(|b| b == d) || !is_member(d))
        });
        match next {
            Some((name, _)) => built.push(name.to_string()),
            None if built.len() == members.len() => return Ok(built),
            None => {
                let left: Vec<&str> = members
                    .iter()
                    .map(|(name, _)| *name)
                    .filter(|name| !built.iter().any(|b| b == name))
                    .collect();
                return Err(format!("cycle: {}", left.join(", ")));
            }
        }
    }
}

/// The members that depend directly on `name`.
pub fn dependents(members: &[Member], name: &str) -> Vec<String> {
    members
        .iter()
        .filter(|(_, deps)| deps.contains(&name))
        .map(|(m, _)| m.to_string())
        .collect()
}
