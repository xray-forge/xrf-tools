#![doc = include_str!("../README.md")]

mod command_answer;
mod command_arguments;

use proc_macro::TokenStream;
use syn::{DeriveInput, Error, parse_macro_input};

/// Describes a struct's named fields, in order, as a command's arguments.
///
/// An argument takes its name and help from the field's name and doc, and its kind from the type and `#[argument(..)]`.
/// An `Option` is optional and a `Vec` repeated. The expansion refers to `::xrf_game_command`, which re-exports the
/// derive.
#[proc_macro_derive(CommandArguments, attributes(argument))]
pub fn command_arguments_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  command_arguments::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}

/// Describes a struct's named fields, in order, as the fields of a command's typed answer.
///
/// A field takes its name, description and JSON type from the field's name, doc and type; an `Option` may be null. The
/// expansion refers to `::xrf_game_command`, which re-exports the derive.
#[proc_macro_derive(CommandAnswer)]
pub fn command_answer_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  command_answer::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
