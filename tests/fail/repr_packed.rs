use explicit_layout::explicit_layout;

#[explicit_layout]
#[repr(packed(2))]
pub struct S {
    a: u32,
}

fn main() {}
