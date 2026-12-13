#![doc = include_str!("../README.md")]

mod setting_schema;

use proc_macro::TokenStream;
use syn::{DeriveInput, Error, parse_macro_input};

/// Describes a type's values as settings: a struct's fields by name, each a number between the bounds its
/// `#[setting(..)]` gives, a list of them, or what its type describes; a unit enum a choice of its variants as they
/// serialize. It expands to `::xrf_setting_schema`, which re-exports it; see the crate's README.
#[proc_macro_derive(SettingSchema, attributes(setting))]
pub fn setting_schema_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  setting_schema::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
