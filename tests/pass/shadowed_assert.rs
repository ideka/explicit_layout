// A user `assert!` macro in scope must not affect the generated code.
#![allow(unused_macros)]

use explicit_layout::explicit_layout;

macro_rules! assert {
    ($($t:tt)*) => {
        compile_error!("user `assert!` was used by generated code")
    };
}

#[explicit_layout]
pub struct S {
    pub a: u8,
    #[offset(8)]
    pub b: u64,
}

const _: () = ::core::assert!(core::mem::offset_of!(S, b) == 8);

fn main() {}
