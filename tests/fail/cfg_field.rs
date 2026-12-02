use explicit_layout::explicit_layout;

#[explicit_layout]
pub struct S {
    pub a: u32,
    #[cfg(any())]
    pub b: u32,
    #[offset(8)]
    pub c: u32,
}

fn main() {}
