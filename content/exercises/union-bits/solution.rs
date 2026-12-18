use std::sync::atomic::{AtomicU32, Ordering};

/// The same 4 bytes, seen as a float or as an integer.
#[repr(C)]
pub union Bits {
    pub float: f32,
    pub int: u32,
}

/// The bits of `f` as a `u32`.
pub fn float_to_bits(f: f32) -> u32 {
    let bits = Bits { float: f };
    // SAFETY: both fields are 4 bytes, and every bit pattern is a valid u32.
    unsafe { bits.int }
}

/// The float whose bits are `u`.
pub fn bits_to_float(u: u32) -> f32 {
    let bits = Bits { int: u };
    // SAFETY: both fields are 4 bytes, and every bit pattern is a valid f32.
    unsafe { bits.float }
}

/// Ticket numbers 1, 2, 3... never repeated, from any thread.
pub fn next_ticket() -> u32 {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
