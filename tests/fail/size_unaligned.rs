use explicit_layout::explicit_layout;

#[explicit_layout(size = 0x6)]
pub struct S {
    a: u32,
}

fn main() {}
