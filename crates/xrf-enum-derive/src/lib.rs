#![doc = include_str!("../README.md")]

mod text_enum;
mod text_variant;

use proc_macro::TokenStream;
use syn::Error;

use crate::text_enum::TextEnum;

/// Implements `Display`, writing each variant's `#[display("text")]`, or its name; see the crate's README.
#[proc_macro_derive(EnumDisplay, attributes(display))]
pub fn enum_display_derive(input: TokenStream) -> TokenStream {
  TextEnum::read(input.into(), "EnumDisplay")
    .map(|declared| declared.expand_display())
    .unwrap_or_else(Error::into_compile_error)
    .into()
}

/// Implements `FromStr`, reading back the text `EnumDisplay` writes, in any ASCII case; see the crate's README.
#[proc_macro_derive(EnumFromStr, attributes(display))]
pub fn enum_from_str_derive(input: TokenStream) -> TokenStream {
  TextEnum::read(input.into(), "EnumFromStr")
    .and_then(|declared| declared.expand_from_str())
    .unwrap_or_else(Error::into_compile_error)
    .into()
}

/// Adds `const VARIANTS: &[Self]`, every variant in declaration order; see the crate's README.
#[proc_macro_derive(EnumVariants)]
pub fn enum_variants_derive(input: TokenStream) -> TokenStream {
  TextEnum::read(input.into(), "EnumVariants")
    .map(|declared| declared.expand_variants())
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
