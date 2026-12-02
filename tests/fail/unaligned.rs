use explicit_layout::explicit_layout;

#[explicit_layout]
pub struct S {
    pub a: u8,
    #[offset(3)]
    pub b: u32,
}

fn main() {}
