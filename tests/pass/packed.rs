use core::mem::{align_of, offset_of, size_of};
use explicit_layout::explicit_layout;

#[explicit_layout(packed)]
pub struct Packed {
    pub a: u8,
    #[offset(3)]
    pub b: u32,
    pub c: u16,
    #[offset(0x11)]
    pub d: u64,
}

const _: () = {
    assert!(offset_of!(Packed, a) == 0);
    assert!(offset_of!(Packed, b) == 3);
    assert!(offset_of!(Packed, c) == 7);
    assert!(offset_of!(Packed, d) == 0x11);
    assert!(size_of::<Packed>() == 0x19);
    assert!(align_of::<Packed>() == 1);
};

fn main() {}
