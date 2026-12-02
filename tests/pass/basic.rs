use core::mem::{offset_of, size_of};
use explicit_layout::explicit_layout;

#[explicit_layout]
#[derive(Debug, Clone, Copy)]
pub struct Basic {
    // No attribute: implicitly at offset 0.
    pub a: u8,
    // Fields without `#[offset]` continue right after the previous one.
    pub b: u8,
    #[offset(0x10)]
    pub c: u32,
    pub d: u32,
    #[offset(32)]
    pub e: u64,
}

// Declared out of order: fields are placed by offset, not declaration order.
#[explicit_layout]
pub struct OutOfOrder {
    #[offset(0x8)]
    pub high: u32,
    #[offset(0x0)]
    pub low: u32,
}

const _: () = {
    assert!(offset_of!(Basic, a) == 0);
    assert!(offset_of!(Basic, b) == 1);
    assert!(offset_of!(Basic, c) == 0x10);
    assert!(offset_of!(Basic, d) == 0x14);
    assert!(offset_of!(Basic, e) == 32);
    assert!(size_of::<Basic>() == 40);

    assert!(offset_of!(OutOfOrder, low) == 0);
    assert!(offset_of!(OutOfOrder, high) == 8);
    assert!(size_of::<OutOfOrder>() == 12);
};

fn main() {}
