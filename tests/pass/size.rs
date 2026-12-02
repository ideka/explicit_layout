use explicit_layout::explicit_layout;

#[explicit_layout(size = 0x20)]
pub struct Aligned {
    a: u8,
    #[offset(0x8)]
    b: u64,
}

#[explicit_layout(packed, size = 0x10)]
pub struct Packed {
    a: u8,
    #[offset(0x3)]
    b: u32,
}

#[explicit_layout(crate = ::explicit_layout, size = 0x8)]
pub struct ExactFit {
    a: u32,
    b: u32,
}

// `repr(align)` raises the struct's alignment; `size` must be a multiple of it.
#[explicit_layout(size = 0x20)]
#[repr(align(16))]
pub struct OverAligned {
    a: u8,
    #[offset(0x4)]
    b: u32,
}

fn main() {
    assert_eq!(core::mem::size_of::<Aligned>(), 0x20);
    assert_eq!(core::mem::size_of::<Packed>(), 0x10);
    assert_eq!(core::mem::size_of::<ExactFit>(), 0x8);
    assert_eq!(core::mem::size_of::<OverAligned>(), 0x20);
    assert_eq!(core::mem::align_of::<OverAligned>(), 16);
    assert_eq!(core::mem::offset_of!(OverAligned, b), 0x4);
}
