// `[u8; N]: Default` only exists for N <= 32, so plain array padding breaks
// `#[derive(Default)]` for large gaps.
use core::mem::offset_of;
use explicit_layout::explicit_layout;

#[explicit_layout]
#[derive(Default)]
pub struct LargeGap {
    pub a: u32,
    #[offset(0x100)]
    pub b: u32,
}

const _: () = assert!(offset_of!(LargeGap, b) == 0x100);

fn main() {
    let s = LargeGap::default();
    assert_eq!(s.a, 0);
    assert_eq!(s.b, 0);
}
