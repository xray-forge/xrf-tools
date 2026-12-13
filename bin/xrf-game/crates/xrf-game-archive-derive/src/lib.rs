#![doc = include_str!("../README.md")]

mod archived_field;
mod archived_field_kind;
mod archived_fields;
mod archived_missing;
mod archived_payload;
mod archived_shape;
mod archived_type;
mod archived_variant;

use proc_macro::TokenStream;
use syn::Error;

use crate::archived_type::ArchivedType;

/// Implements `xrf_game_objects::Archived`, and `StateDigest` for a type without generics; see the crate's README.
#[proc_macro_derive(Archived, attributes(archived))]
pub fn archived_derive(input: TokenStream) -> TokenStream {
  ArchivedType::read(input.into())
    .map(|declared| declared.expand())
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
