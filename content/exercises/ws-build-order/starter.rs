/// A workspace member: its name and the names of its dependencies.
pub type Member<'a> = (&'a str, Vec<&'a str>);

/// The order in which Cargo would build the members.
pub fn build_order(members: &[Member]) -> Result<Vec<String>, String> {
    // Your code here
    todo!("order {members:?}")
}

/// The members that depend directly on `name`.
pub fn dependents(members: &[Member], name: &str) -> Vec<String> {
    // Your code here
    todo!("who depends on {name} in {members:?}")
}
