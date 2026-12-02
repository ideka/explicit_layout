use core::mem::{align_of, offset_of, size_of};
use explicit_layout::explicit_layout;

#[explicit_layout(packed(2))]
pub struct S {
    a: u8,
    b: u32, // aligned to 2, not 4
    #[offset(0x6)]
    c: u64, // only needs 2-alignment
    #[offset(0x10)]
    d: u8,
    e: u16,
}

#[explicit_layout(packed(2), size = 0x20)]
pub struct WithSize {
    a: u8,
    #[offset(0x2)]
    b: u32,
}

fn main() {
    assert_eq!(offset_of!(S, b), 2);
    assert_eq!(offset_of!(S, c), 6);
    assert_eq!(offset_of!(S, e), 0x12);
    assert_eq!(align_of::<S>(), 2);
    assert_eq!(size_of::<WithSize>(), 0x20);
}
