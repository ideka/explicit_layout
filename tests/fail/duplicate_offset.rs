use explicit_layout::explicit_layout;

#[explicit_layout]
pub struct S {
    #[offset(8)]
    pub a: u32,
    #[offset(8)]
    pub b: u32,
}

fn main() {}
