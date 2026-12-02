use explicit_layout::explicit_layout;

#[explicit_layout(packed(2))]
pub struct S {
    a: u8,
    #[offset(0x3)]
    b: u32,
}

fn main() {}
