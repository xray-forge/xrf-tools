use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::{Error, Fields};

use crate::archived_fields::ArchivedFields;
use crate::archived_type::ArchivedType;

/// Payload of a variant: nothing, named fields archived as a struct, or a tuple's fields.
///
/// A tuple's fields have no names, so a save holds them in declaration order.
pub(crate) enum ArchivedPayload {
  Unit,
  Named(ArchivedFields),
  Unnamed(usize),
}

impl ArchivedPayload {
  /// Reads `fields`. A tuple's fields accept no `#[archived(...)]` attribute, since they have no names in a save.
  pub(crate) fn read(fields: &Fields) -> syn::Result<Self> {
    match fields {
      Fields::Unit => Ok(Self::Unit),
      Fields::Named(_) => ArchivedFields::read(fields).map(Self::Named),
      Fields::Unnamed(unnamed) => {
        match unnamed
          .unnamed
          .iter()
          .flat_map(|field| &field.attrs)
          .find(|attribute| attribute.path().is_ident("archived"))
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

  /// Expands the writing of the payload, bound by [`ArchivedPayload::expand_bindings`], into `writer`.
  pub(crate) fn expand_write(&self) -> TokenStream {
    match self {
      Self::Unit => TokenStream::new(),
      Self::Named(fields) => fields.expand_write(),
      Self::Unnamed(count) => {
        let archive: TokenStream = ArchivedType::get_crate_path();
        let bindings: Vec<Ident> = Self::get_bindings(*count);

        quote! { #( #archive::Archived::write(#bindings, writer); )* }
      }
    }
  }

  /// Expands an expression that reads the variant `constructor` from `reader`, for the type `owner`.
  pub(crate) fn expand_read(&self, owner: &str, constructor: &TokenStream) -> TokenStream {
    match self {
      Self::Unit => constructor.clone(),
      Self::Named(fields) => fields.expand_read(owner, constructor),
      Self::Unnamed(count) => {
        let archive: TokenStream = ArchivedType::get_crate_path();
        let reads = (0..*count).map(|_| quote! { #archive::Archived::read(reader)? });

        quote! { #constructor( #(#reads),* ) }
      }
    }
  }

  fn get_bindings(count: usize) -> Vec<Ident> {
    (0..count).map(|index| format_ident!("value_{index}")).collect()
  }
}
