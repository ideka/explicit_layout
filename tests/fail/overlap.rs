use explicit_layout::explicit_layout;

#[explicit_layout]
pub struct S {
    pub a: u64,
    #[offset(4)]
    pub b: u32,
}

fn main() {}
