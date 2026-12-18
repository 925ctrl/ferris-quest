/// The same 4 bytes, seen as a float or as an integer.
#[repr(C)]
pub union Bits {
    pub float: f32,
    pub int: u32,
}

/// The bits of `f` as a `u32`.
pub fn float_to_bits(f: f32) -> u32 {
    // Your code here
    todo!("the bits of {f}")
}

/// The float whose bits are `u`.
pub fn bits_to_float(u: u32) -> f32 {
    // Your code here
    todo!("the float with bits {u:#x}")
}

/// Ticket numbers 1, 2, 3... never repeated, from any thread.
pub fn next_ticket() -> u32 {
    // Your code here
    todo!("the next ticket")
}
