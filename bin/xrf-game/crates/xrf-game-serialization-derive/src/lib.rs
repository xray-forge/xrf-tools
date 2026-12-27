#![doc = include_str!("../README.md")]

mod state_field;
mod state_field_kind;
mod state_fields;
mod state_missing;
mod state_payload;
mod state_shape;
mod state_type;
mod state_variant;

use proc_macro::TokenStream;
use syn::Error;

use crate::state_type::StateType;

/// Derives `xrf_game_serialization::StateSerialize`. The crate's README lists the attributes.
#[proc_macro_derive(StateSerialize, attributes(state))]
pub fn state_serialize_derive(input: TokenStream) -> TokenStream {
  StateType::read(input.into())
    .map(|declared| declared.expand())
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
