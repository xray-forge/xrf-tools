use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::{Error, Fields};

use crate::archived_fields::ArchivedFields;
use crate::archived_type::ArchivedType;

/// What a variant carries: nothing, named fields written as a struct by name, or a tuple's fields written in order
/// inside the variant, as a wrapped value is: a tuple's fields have no names, so a save keeps them only as declared.
pub(crate) enum ArchivedPayload {
  Unit,
  Named(ArchivedFields),
  Unnamed(usize),
}

impl ArchivedPayload {
  /// Reads `fields`; a tuple's fields take no `#[archived(...)]` attribute, having no name to save them by.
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

  /// The pattern after the variant's path binding what it carries.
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

  /// Writes what the variant carries, bound by [`ArchivedPayload::expand_bindings`], into `writer`.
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

  /// An expression reading the variant `constructor` from `reader`, for `owner`.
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
