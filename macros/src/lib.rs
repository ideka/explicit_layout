//! Proc macro implementation for the `explicit_layout` crate. Use that crate
//! instead of depending on this one directly.

use proc_macro::TokenStream;
use syn::{ItemStruct, parse_macro_input};

/// Lays out a struct as `#[repr(C)]` with explicit field offsets, generating
/// the padding in between and compile-time checks for the result.
///
/// See the crate-level docs for a walkthrough.
///
/// # Syntax
///
/// ```text
/// #[explicit_layout]
/// #[explicit_layout(packed, size = N, crate = path)]
/// ```
///
/// All parameters are optional, may appear in any order, and at most once each:
///
/// - `packed` or `packed(N)`: lay out the struct as `#[repr(C, packed(N))]`.
///   Plain `packed` is equivalent to `packed(1)`. `N` must be a power of two.
/// - `size = N`: the struct's total size. Trailing padding is added to reach
///   it. Must be a multiple of the struct's alignment.
/// - `crate = path`: the path to this crate, used to name `Padding`.
///   Defaults to `::explicit_layout`; only needed if the crate is renamed in
///   `Cargo.toml` or re-exported from another crate.
///
/// # Field offsets
///
/// `#[offset(N)]` on a field places it at byte offset `N`, which must be an
/// integer literal. Fields without `#[offset]` follow the previous field
/// using normal `repr(C)` placement, and the first field is placed at offset 0
/// if not otherwise specified.
///
/// Offsets don't need to be in order: fields are sorted by offset in the
/// generated struct, and any field without `#[offset]` is placed in order
/// after the field declared before it.
///
/// # Generated code
///
/// - `#[repr(C)]`, plus `#[repr(packed(N))]` if requested.
/// - Private padding fields named `__padding0`, `__padding1`, etc., of type
///   `Padding<N>`, wherever there's a gap, and after the last field
///   when `size` is given.
/// - A `const` block asserting every specified offset and the size.
///
/// Since fields are added, place `#[explicit_layout]` above any `#[derive]`s
/// so they see the final struct.
///
/// Padding fields are private, so struct literals only work in the module
/// that defines the struct, where they must fill the padding fields too (e.g.
/// with `..Default::default()`). Elsewhere, use `Default::default()` or a
/// constructor.
///
/// # Compile errors
///
/// The struct fails to compile if:
///
/// - two fields have the same offset, or a field has more than one `#[offset]`;
/// - a field's offset overlaps the fields before it;
/// - an offset is not a multiple of its field's alignment (as capped by
///   `packed(N)`, if given);
/// - the fields don't fit in `size`, or `size` is not a multiple of the
///   struct's alignment;
/// - the struct has `#[repr(C)]` or `#[repr(packed)]` (use the `packed`
///   parameter instead), generic parameters, unnamed fields, or `#[cfg]` on a
///   field.
///
/// # Examples
///
/// ```
/// use explicit_layout::explicit_layout;
///
/// #[explicit_layout(size = 0x20)]
/// #[derive(Debug, Default)]
/// pub struct Entity {
///     id: u32,
///     #[offset(0x10)]
///     position: [f32; 3],
/// }
///
/// assert_eq!(core::mem::offset_of!(Entity, position), 0x10);
/// assert_eq!(core::mem::size_of::<Entity>(), 0x20);
/// ```
///
/// Overlapping fields don't compile:
///
/// ```compile_fail
/// # use explicit_layout::explicit_layout;
/// #[explicit_layout]
/// struct Overlap {
///     a: u64,
///     #[offset(0x4)] // `a` ends at 0x8
///     b: u32,
/// }
/// ```
///
/// Neither do unaligned offsets, unless the struct is packed:
///
/// ```compile_fail
/// # use explicit_layout::explicit_layout;
/// #[explicit_layout]
/// struct Unaligned {
///     a: u8,
///     #[offset(0x1)]
///     b: u32,
/// }
/// ```
///
/// ```
/// # use explicit_layout::explicit_layout;
/// #[explicit_layout(packed)]
/// struct Unaligned {
///     a: u8,
///     #[offset(0x1)]
///     b: u32,
/// }
/// ```
#[proc_macro_attribute]
pub fn explicit_layout(params: TokenStream, item: TokenStream) -> TokenStream {
    explicit_layout::expand(
        parse_macro_input!(params as explicit_layout::Params),
        parse_macro_input!(item as ItemStruct),
    )
    .unwrap_or_else(|x| x.to_compile_error())
    .into()
}

mod explicit_layout;

#[cfg(test)]
mod tests;
