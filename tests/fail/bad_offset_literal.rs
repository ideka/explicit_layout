use explicit_layout::explicit_layout;

#[explicit_layout]
pub struct S {
    #[offset("x")]
    pub a: u32,
}

fn main() {}
