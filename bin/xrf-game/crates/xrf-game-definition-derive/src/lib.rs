#![doc = include_str!("../README.md")]

mod definition;
mod definition_attributes;
mod definition_choice;
mod definition_field;
mod definition_help;
mod definition_literal;

use proc_macro::TokenStream;
use syn::{DeriveInput, Error, parse_macro_input};

/// Derives the schema and the reading of a definition, or of a part of one, from a struct with named fields.
///
/// The expansion uses `::xrf_game_definition`, which re-exports this macro. The crate's README lists the attributes.
#[proc_macro_derive(Definition, attributes(definition, field))]
pub fn definition_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  definition::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}

/// Derives the reading of an enum of plain variants, each written as its name in snake case.
///
/// The expansion uses `::xrf_game_definition`, which re-exports this macro.
#[proc_macro_derive(DefinitionChoice)]
pub fn definition_choice_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  definition_choice::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
