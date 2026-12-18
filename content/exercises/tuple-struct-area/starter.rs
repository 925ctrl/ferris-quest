/// A plot of land: width and height in metres.
pub struct Plot(pub u32, pub u32);

/// Square metres of the plot.
pub fn area(plot: &Plot) -> u32 {
    // Your code here
    todo!("area of {} x {}", plot.0, plot.1)
}

/// Metres of fence needed to go all the way round.
pub fn fence(plot: &Plot) -> u32 {
    // Your code here
    todo!("fence for {} x {}", plot.0, plot.1)
}
