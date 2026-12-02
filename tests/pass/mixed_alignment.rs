// A group that starts at a nonzero offset and contains fields of different
// alignments. Real layout: a @ 4..8, b @ 8..16, so `c` at 0x10 does not
// overlap anything.
use core::mem::{offset_of, size_of};
use explicit_layout::explicit_layout;

#[explicit_layout]
pub struct MixedAlignment {
    #[offset(4)]
    pub a: u32,
    pub b: u64,
    #[offset(0x10)]
    pub c: u8,
}

const _: () = {
    assert!(offset_of!(MixedAlignment, a) == 4);
    assert!(offset_of!(MixedAlignment, b) == 8);
    assert!(offset_of!(MixedAlignment, c) == 0x10);
    assert!(size_of::<MixedAlignment>() == 0x18);
};

fn main() {}
