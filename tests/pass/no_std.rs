// The generated code must not reference `::std`, so it works in `#![no_std]`
// crates. `std` is linked (a binary needs a panic handler), but under a
// different name, so `::std` paths do not resolve.
#![no_std]

extern crate std as _std;

use core::mem::offset_of;
use explicit_layout::explicit_layout;

#[explicit_layout]
pub struct NoStd {
    pub a: u8,
    #[offset(8)]
    pub b: u64,
}

#[explicit_layout(packed)]
pub struct NoStdPacked {
    pub a: u8,
    #[offset(3)]
    pub b: u64,
}

const _: () = {
    assert!(offset_of!(NoStd, b) == 8);
    assert!(offset_of!(NoStdPacked, b) == 3);
};

fn main() {}
