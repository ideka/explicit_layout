// User items with the same names as the `core::mem` items the macro uses must
// not affect the generated code.
#![allow(dead_code, unused_macros)]

use explicit_layout::explicit_layout;

fn size_of() {}
fn align_of() {}
macro_rules! offset_of {
    ($($t:tt)*) => {
        compile_error!("user `offset_of!` was used by generated code")
    };
}

#[explicit_layout]
pub struct S {
    pub a: u8,
    pub b: u16,
    #[offset(8)]
    pub c: u32,
    #[offset(16)]
    pub d: u64,
}

const _: () = {
    assert!(core::mem::offset_of!(S, c) == 8);
    assert!(core::mem::offset_of!(S, d) == 16);
};

fn main() {}
