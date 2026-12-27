#![doc = include_str!("../README.md")]

mod setting_about;
mod setting_schema;

use proc_macro::TokenStream;
use syn::{DeriveInput, Error, parse_macro_input};

/// Implements `SettingSchema` for a struct with named fields, described by `#[setting(..)]`, or for a unit enum, a
/// choice of its variants as they serialize; see the crate's README.
#[proc_macro_derive(SettingSchema, attributes(setting))]
pub fn setting_schema_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  setting_schema::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
