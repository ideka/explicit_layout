// Field types referring to `Self` (common for FFI linked lists).
use core::mem::offset_of;
use explicit_layout::explicit_layout;

#[explicit_layout]
pub struct Node {
    pub next: *const Self,
    #[offset(0x10)]
    pub value: u32,
}

const _: () = assert!(offset_of!(Node, value) == 0x10);

fn main() {}
