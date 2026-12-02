use std::{collections::BTreeMap, mem};

use proc_macro2::{Literal, TokenStream, TokenTree};
use quote::{ToTokens, format_ident, quote, quote_spanned};
use syn::{
    Error, Field, Fields, FieldsNamed, ItemStruct, LitInt, Meta, Path, Result, Token, Type,
    parenthesized,
    parse::{Parse, ParseStream},
    parse_quote,
    punctuated::Punctuated,
    token,
};

mod kw {
    syn::custom_keyword!(packed);
    syn::custom_keyword!(size);
}

enum Param {
    Packed(kw::packed, usize),
    Size(kw::size, usize),
    Crate(Token![crate], Path),
}

impl Parse for Param {
    fn parse(input: ParseStream) -> Result<Self> {
        let la = input.lookahead1();
        if la.peek(kw::packed) {
            let kw = input.parse()?;

            let n = if input.peek(token::Paren) {
                let content;
                parenthesized!(content in input);
                let lit: LitInt = content.parse()?;
                let value: usize = lit.base10_parse()?;
                if !value.is_power_of_two() {
                    return Err(Error::new_spanned(
                        lit,
                        "packed alignment must be a power of two",
                    ));
                }
                value
            } else {
                1
            };

            Ok(Param::Packed(kw, n))
        } else if la.peek(kw::size) {
            let kw = input.parse()?;
            input.parse::<Token![=]>()?;
            let lit: LitInt = input.parse()?;
            Ok(Param::Size(kw, lit.base10_parse()?))
        } else if la.peek(Token![crate]) {
            let kw = input.parse()?;
            input.parse::<Token![=]>()?;
            Ok(Param::Crate(kw, input.parse()?))
        } else {
            Err(la.error())
        }
    }
}

pub struct Params {
    packed: Option<usize>,
    size: Option<usize>,
    crate_path: Path,
}

impl Parse for Params {
    fn parse(input: ParseStream) -> Result<Self> {
        let (mut packed, mut size, mut crate_path) = (None, None, None);
        for param in Punctuated::<Param, Token![,]>::parse_terminated(input)? {
            match param {
                Param::Packed(kw, n) => set_once(&mut packed, kw, n)?,
                Param::Size(kw, value) => set_once(&mut size, kw, value)?,
                Param::Crate(kw, path) => set_once(&mut crate_path, kw, path)?,
            }
        }
        Ok(Self {
            packed,
            size,
            crate_path: crate_path.unwrap_or_else(|| parse_quote!(::explicit_layout)),
        })
    }
}

fn set_once<T>(slot: &mut Option<T>, key: impl ToTokens, value: T) -> Result<()> {
    match slot.replace(value) {
        Some(_) => Err(Error::new_spanned(
            &key,
            format!("duplicate `{}`", key.to_token_stream()),
        )),
        None => Ok(()),
    }
}

#[expect(clippy::needless_pass_by_value)]
pub fn expand(params: Params, mut item: ItemStruct) -> Result<TokenStream> {
    if !item.generics.params.is_empty() {
        return Err(Error::new_spanned(item.generics, "generics not supported"));
    }

    for attr in &item.attrs {
        let Meta::List(list) = &attr.meta else {
            continue;
        };
        if !list.path.is_ident("repr") {
            continue;
        }
        for tt in list.tokens.clone() {
            let TokenTree::Ident(ident) = tt else {
                continue;
            };
            let msg = match ident.to_string().as_str() {
                "packed" => "use `#[explicit_layout(packed(N))]` instead",
                "C" => "`#[explicit_layout]` already implies `#[repr(C)]`",
                _ => continue,
            };
            return Err(Error::new_spanned(ident, msg));
        }
    }

    let mut asserts = vec![];
    let mut field_groups: BTreeMap<usize, Vec<Field>> = BTreeMap::new();
    {
        let Fields::Named(FieldsNamed { named, .. }) = mem::replace(&mut item.fields, Fields::Unit)
        else {
            return Err(Error::new_spanned(
                &item.ident,
                "unnamed field structs not supported",
            ));
        };

        let mut offset = 0_usize;
        for mut field in named {
            if let Some(attr) = field.attrs.iter().find(|a| a.path().is_ident("cfg")) {
                return Err(Error::new_spanned(
                    attr,
                    "`#[cfg]` on fields is not supported",
                ));
            }

            if let Some(index) = field.attrs.iter().position(|x| x.path().is_ident("offset")) {
                let attr = field.attrs.remove(index);
                let lit = attr.parse_args::<LitInt>()?;
                offset = lit.base10_parse::<usize>()?;

                if field_groups.contains_key(&offset) {
                    return Err(Error::new_spanned(attr, "duplicate offset"));
                }
            }

            if let Some(attr) = field.attrs.iter().find(|x| x.path().is_ident("offset")) {
                return Err(Error::new_spanned(attr, "duplicate offset attribute"));
            }

            {
                let group = field_groups.entry(offset).or_default();

                if group.is_empty() {
                    let item_ident = &item.ident;
                    let field_ident = field.ident.as_ref().unwrap();
                    let err_msg = format!("`{field_ident}` not at offset {offset:#x}");
                    asserts.push(quote_spanned! {field_ident.span()=>
                        ::core::assert!(
                            ::core::mem::offset_of!(#item_ident, #field_ident) == #offset,
                            #err_msg,
                        );
                    });
                }

                group.push(field);
            }
        }
    }

    if let Some(size) = params.size {
        let item_ident = &item.ident;
        asserts.push(quote! {
            ::core::assert!(
                #size.next_multiple_of(::core::mem::align_of::<#item_ident>()) == #size,
                "requested size not multiple of the struct's alignment",
            );
            ::core::assert!(
                ::core::mem::size_of::<#item_ident>() == #size,
                "requested size not met",
            );
        });
    }

    rebuild_struct(&params, field_groups, &mut item);

    Ok(quote! {
        #item

        const _: () = {
            #(#asserts)*
        };
    })
}

fn rebuild_struct(
    params: &Params,
    field_groups: BTreeMap<usize, Vec<Field>>,
    item: &mut ItemStruct,
) {
    // Add repr attributes
    item.attrs.push(parse_quote! { #[repr(C)] });
    if let Some(n) = params.packed {
        let n = Literal::usize_unsuffixed(n);
        item.attrs.push(parse_quote! { #[repr(packed(#n))] });
    }

    let align_of = |ty: &Type| {
        if let Some(n) = params.packed {
            quote! {(
                if ::core::mem::align_of::<#ty>() < #n {
                    ::core::mem::align_of::<#ty>()
                } else {
                    #n
                }
            )}
        } else {
            quote! { ::core::mem::align_of::<#ty>() }
        }
    };

    let padding = |idx: usize, len: TokenStream| -> Field {
        let ident = format_ident!("__padding{idx}");
        let crate_path = &params.crate_path;
        parse_quote! {
            #ident: #crate_path::Padding::<#len>
        }
    };

    let mut end = quote! { 0_usize };
    let mut fields = FieldsNamed {
        brace_token: token::Brace::default(),
        named: Punctuated::default(),
    };
    let group_count = field_groups.len();
    for (index, (group_offset, group_fields)) in field_groups.into_iter().enumerate() {
        // Calculate and add padding field
        if group_offset != 0 {
            // Point errors at the group's first field
            let span = group_fields[0].ident.as_ref().unwrap().span();

            let overlapping_check = {
                let err_msg = format!("overlapping offset: {group_offset:#x}");
                quote_spanned! {span=>
                    ::core::assert!(
                        #end <= #group_offset,
                        #err_msg,
                    )
                }
            };

            let alignment_check = {
                let ty = &group_fields[0].ty;
                let align = align_of(ty);
                let err_msg = format!("unaligned offset: {group_offset:#x}");
                quote_spanned! {span=>
                    ::core::assert!(
                        #group_offset.next_multiple_of(#align) == #group_offset,
                        #err_msg,
                    )
                }
            };

            fields.named.push(padding(
                index,
                quote! {{
                    #overlapping_check;
                    #alignment_check;
                    #group_offset - #end
                }},
            ));
        }

        // Update end value (where the last field of this group ends)
        end = quote! { #group_offset };
        for field in &group_fields {
            let ty = &field.ty;
            let align = align_of(ty);
            end = quote! { ((#end).next_multiple_of(#align) + ::core::mem::size_of::<#ty>()) };
        }

        // Add all fields in group
        for field in group_fields {
            fields.named.push(field);
        }
    }

    // Add end padding to meet requested size
    if let Some(size) = params.size {
        let err_msg = format!("fields exceed size {size:#x}");
        fields.named.push(padding(
            group_count,
            quote! {{
                ::core::assert!(#end <= #size, #err_msg);
                #size - #end
            }},
        ));
    }

    // Set new fields
    item.fields = Fields::Named(fields);
}
