use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::{Error, Fields};

use crate::state_fields::StateFields;
use crate::state_type::StateType;

/// Payload of a variant: nothing, named fields serialized as a struct, or a tuple's fields.
///
/// A tuple's fields have no names, so a save holds them in declaration order.
pub(crate) enum StatePayload {
  Unit,
  Named(StateFields),
  Unnamed(usize),
}

impl StatePayload {
  /// Reads `fields`. A tuple's fields accept no `#[state(...)]` attribute, since they have no names in a save.
  pub(crate) fn read(fields: &Fields) -> syn::Result<Self> {
    match fields {
      Fields::Unit => Ok(Self::Unit),
      Fields::Named(_) => StateFields::read(fields).map(Self::Named),
      Fields::Unnamed(unnamed) => {
        match unnamed
          .unnamed
          .iter()
          .flat_map(|field| &field.attrs)
          .find(|attribute| attribute.path().is_ident("state"))
        {
          Some(attribute) => Err(Error::new_spanned(
            attribute,
            "a tuple's fields are saved in order, never by kind",
          )),
          None => Ok(Self::Unnamed(unnamed.unnamed.len())),
        }
      }
    }
  }

  /// Expands the pattern that binds the payload, placed after the variant's path.
  pub(crate) fn expand_bindings(&self) -> TokenStream {
    match self {
      Self::Unit => TokenStream::new(),
      Self::Named(fields) => fields.expand_bindings(),
      Self::Unnamed(count) => {
        let bindings: Vec<Ident> = Self::get_bindings(*count);

        quote! { ( #(#bindings),* ) }
      }
    }
  }

  /// Expands the writing of the payload, bound by [`StatePayload::expand_bindings`], into `writer`.
  pub(crate) fn expand_write(&self) -> TokenStream {
    match self {
      Self::Unit => TokenStream::new(),
      Self::Named(fields) => fields.expand_write(),
      Self::Unnamed(count) => {
        let serialization: TokenStream = StateType::get_crate_path();
        let bindings: Vec<Ident> = Self::get_bindings(*count);

        quote! { #( #serialization::StateSerialize::write(#bindings, writer); )* }
      }
    }
  }

  /// Expands an expression that reads the variant `constructor` from `reader`, for the type `owner`.
  pub(crate) fn expand_read(&self, owner: &str, constructor: &TokenStream) -> TokenStream {
    match self {
      Self::Unit => constructor.clone(),
      Self::Named(fields) => fields.expand_read(owner, constructor),
      Self::Unnamed(count) => {
        let serialization: TokenStream = StateType::get_crate_path();
        let reads = (0..*count).map(|_| quote! { #serialization::StateSerialize::read(reader)? });

        quote! { #constructor( #(#reads),* ) }
      }
    }
  }

  fn get_bindings(count: usize) -> Vec<Ident> {
    (0..count).map(|index| format_ident!("value_{index}")).collect()
  }
}
