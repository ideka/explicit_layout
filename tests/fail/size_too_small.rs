use explicit_layout::explicit_layout;

#[explicit_layout(size = 0x8)]
pub struct S {
    a: u32,
    #[offset(0x8)]
    b: u32,
}

fn main() {}
