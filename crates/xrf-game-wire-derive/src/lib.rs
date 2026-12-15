#![doc = include_str!("../README.md")]

mod command_arguments;

use proc_macro::TokenStream;
use syn::{DeriveInput, Error, parse_macro_input};

/// Describes a struct's fields as a command's arguments, in order: each named as written, its doc its help, its kind
/// from its type and its `#[argument(..)]`, an `Option` optional and a `Vec` repeated. It expands to
/// `::xrf_game_wire`, which re-exports it; see the crate's README.
#[proc_macro_derive(CommandArguments, attributes(argument))]
pub fn command_arguments_derive(input: TokenStream) -> TokenStream {
  let input: DeriveInput = parse_macro_input!(input as DeriveInput);

  command_arguments::expand(&input)
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
