use core::mem::{offset_of, size_of};
use explicit_layout::explicit_layout;

#[explicit_layout]
pub struct Empty {}

#[explicit_layout]
pub struct Single {
    #[offset(0x20)]
    pub only: u32,
}

const _: () = {
    assert!(size_of::<Empty>() == 0);
    assert!(offset_of!(Single, only) == 0x20);
    assert!(size_of::<Single>() == 0x24);
};

fn main() {}
