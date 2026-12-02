//! Unit tests for the expansion logic. These check error *messages* (not
//! spans), so the wording can be pinned down without snapshot files.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{ItemStruct, parse_quote};

use crate::explicit_layout::{Params, expand};

fn expand_err(params: Params, item: ItemStruct) -> String {
    match expand(params, item) {
        Ok(tokens) => panic!("expected an error, got expansion:\n{tokens}"),
        Err(err) => err.to_string(),
    }
}

fn params_err(tokens: TokenStream) -> String {
    match syn::parse2::<Params>(tokens) {
        Ok(_) => panic!("expected params to fail to parse"),
        Err(err) => err.to_string(),
    }
}

#[track_caller]
fn assert_contains(msg: &str, needle: &str) {
    assert!(
        msg.contains(needle),
        "error message {msg:?} does not contain {needle:?}"
    );
}

#[track_caller]
fn assert_err_contains(params: Params, item: ItemStruct, needle: &str) {
    assert_contains(&expand_err(params, item), needle);
}

#[test]
fn duplicate_offset() {
    assert_err_contains(
        parse_quote!(),
        parse_quote! {
            struct S {
                #[offset(8)] a: u32,
                #[offset(8)] b: u32,
            }
        },
        "duplicate offset",
    );
}

#[test]
fn duplicate_offset_attr() {
    assert_err_contains(
        parse_quote!(),
        parse_quote! {
            struct S {
                #[offset(0)]
                #[offset(4)]
                a: u32,
            }
        },
        "duplicate offset attribute",
    );
}

#[test]
fn tuple_struct() {
    assert_err_contains(
        parse_quote!(),
        parse_quote! { struct S(u32, u32); },
        "unnamed field",
    );
}

#[test]
fn unit_struct() {
    assert_err_contains(parse_quote!(), parse_quote! { struct S; }, "unnamed field");
}

#[test]
fn generic_struct() {
    assert_err_contains(
        parse_quote!(),
        parse_quote! {
            struct S<T> {
                a: T,
                #[offset(8)] b: u8,
            }
        },
        "generic",
    );
}

#[test]
fn packed_bad_argument() {
    assert_contains(&params_err(quote!(packed(3))), "power of two");
    assert_contains(&params_err(quote!(packed(2, 4))), "unexpected token");
    assert_contains(&params_err(quote!(packed = 2)), "expected `,`");
}

#[test]
fn repr_packed() {
    assert_err_contains(
        parse_quote!(),
        parse_quote! {
            #[repr(packed(2))]
            struct S { a: u32 }
        },
        "packed(N)",
    );
}

#[test]
fn repr_c() {
    assert_err_contains(
        parse_quote!(),
        parse_quote! {
            #[repr(C)]
            struct S { a: u32 }
        },
        "already implies",
    );
}

#[test]
fn repr_align_allowed() {
    let item: ItemStruct = parse_quote! {
        #[repr(align(16))]
        struct S { a: u32 }
    };
    if let Err(err) = expand(parse_quote!(), item) {
        panic!("repr(align) should be allowed: {err}");
    }
}

#[test]
fn unknown_param() {
    assert_contains(&params_err(quote!(foo)), "expected one of");
}

#[test]
fn missing_eq() {
    assert_contains(&params_err(quote!(size 8)), "expected `=`");
}

#[test]
fn duplicate_params() {
    assert_contains(&params_err(quote!(packed, packed)), "duplicate `packed`");
    assert_contains(&params_err(quote!(size = 8, size = 16)), "duplicate `size`");
    assert_contains(
        &params_err(quote!(crate = a, crate = b)),
        "duplicate `crate`",
    );
}

#[test]
fn valid_params() {
    for tokens in [
        quote!(),
        quote!(packed),
        quote!(packed,),
        quote!(packed(4)),
        quote!(size = 0x10),
        quote!(crate = ::foo::bar, packed, size = 16),
    ] {
        if let Err(err) = syn::parse2::<Params>(tokens.clone()) {
            panic!("`{tokens}` failed to parse: {err}");
        }
    }
}

#[test]
fn offset_assert_names_field() {
    let tokens = expand(
        parse_quote!(),
        parse_quote! {
            struct S {
                a: u8,
                #[offset(8)] field_b: u32,
            }
        },
    )
    .expect("expansion should succeed")
    .to_string();

    // The offset assertion should carry a message naming the field, so a
    // failure is not just a bare `assertion failed`.
    assert!(
        tokens.contains("`field_b`"),
        "generated code has no assertion message naming `field_b`:\n{tokens}"
    );
}

#[test]
fn cfg_on_field() {
    assert_err_contains(
        parse_quote!(),
        parse_quote! {
            struct S {
                a: u32,
                #[cfg(any())]
                b: u32,
            }
        },
        "not supported",
    );
}
