/// The value of the cell, or None if it is off the map.
pub fn cell(grid: &[Vec<u32>], row: usize, col: usize) -> Option<u32> {
    let line = grid.get(row)?;
    line.get(col).copied()
}

/// The sum of both cells, or None if either is off the map.
pub fn step_cost(grid: &[Vec<u32>], from: (usize, usize), to: (usize, usize)) -> Option<u32> {
    Some(cell(grid, from.0, from.1)? + cell(grid, to.0, to.1)?)
}
