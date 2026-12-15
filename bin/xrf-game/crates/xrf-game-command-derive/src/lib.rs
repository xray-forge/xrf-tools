#![doc = include_str!("../README.md")]

mod command_answer;
mod command_arguments;

use proc_macro::TokenStream;
use syn::{DeriveInput, Error, parse_macro_input};

/// Describes a struct's fields as a command's arguments, in order: each named as written, its doc its help, its kind
/// from its type and its `#[argument(..)]`, an `Option` optional and a `Vec` repeated. It expands to
/// `::xrf_game_command`, which re-exports it; see the crate's README.
#[proc_macro_derive(CommandArguments, attributes(argument))]
pub fn command_arguments_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  command_arguments::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}

/// Describes a struct's fields as the fields of a command's typed answer, in order: each named as written, its doc its
/// description, its JSON type from its type, an `Option` one that may be null. It expands to
/// `::xrf_game_command`, which re-exports it; see the crate's README.
#[proc_macro_derive(CommandAnswer)]
pub fn command_answer_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  command_answer::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
