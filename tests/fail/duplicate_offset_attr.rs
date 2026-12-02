use explicit_layout::explicit_layout;

#[explicit_layout]
pub struct S {
    #[offset(0)]
    #[offset(4)]
    pub a: u32,
}

fn main() {}
