#![doc = include_str!("../README.md")]

mod definition;
mod definition_choice;
mod definition_field;
mod definition_help;
mod definition_literal;

use proc_macro::TokenStream;
use syn::{DeriveInput, Error, parse_macro_input};

/// Describes a struct as a definition, or a part of one, and writes its reading: each field named as written, its doc
/// its help, its type and `#[field(..)]` how it is written. It expands to `::xrf_game_definition`, which re-exports it;
/// see the crate's README.
#[proc_macro_derive(Definition, attributes(definition, field))]
pub fn definition_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  definition::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}

/// Reads an enum of plain variants from one word each, the variant's name in snake case, its doc the word's help. It
/// expands to `::xrf_game_definition`, which re-exports it; see the crate's README.
#[proc_macro_derive(DefinitionChoice)]
pub fn definition_choice_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  definition_choice::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
