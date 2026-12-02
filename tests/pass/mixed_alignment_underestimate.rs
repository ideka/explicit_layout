// A group whose start is aligned for its first field but not for a later one.
// Real layout: a @ 4..8, b @ 8..12, c padded to 16..24, so `d` at 0x18 is the
// first free offset (a naive "lay out from 0, then add the offset" approach
// computes 20 here).
use core::mem::offset_of;
use explicit_layout::explicit_layout;

#[explicit_layout]
pub struct S {
    #[offset(4)]
    pub a: u32,
    pub b: u32,
    pub c: u64,
    #[offset(0x18)]
    pub d: u8,
}

const _: () = {
    assert!(offset_of!(S, b) == 8);
    assert!(offset_of!(S, c) == 16);
    assert!(offset_of!(S, d) == 0x18);
};

fn main() {}
