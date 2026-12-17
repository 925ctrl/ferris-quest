/// Raises the level by one and adds a star to the title.
pub fn level_up(level: &mut u32, title: &mut String) {
    *level += 1;
    title.push('★');
}
