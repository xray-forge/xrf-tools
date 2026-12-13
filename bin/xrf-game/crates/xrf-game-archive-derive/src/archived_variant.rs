use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{Error, Fields, LitInt, Variant};

use crate::archived_fields::ArchivedFields;

/// One variant of an archived enum: its name, which a save writes, its fixed tag, which the digest takes, and its named
/// fields, if any.
pub(crate) struct ArchivedVariant {
  ident: Ident,
  name: String,
  pub(crate) tag: u8,
  fields: Option<ArchivedFields>,
}

impl ArchivedVariant {
  /// Reads `variant`, whose `#[archived(tag = N)]` is required: the digest never depends on declaration order.
  pub(crate) fn read(variant: &Variant) -> syn::Result<Self> {
    let mut tag: Option<u8> = None;

    for attribute in variant
      .attrs
      .iter()
      .filter(|attribute| attribute.path().is_ident("archived"))
    {
      attribute.parse_nested_meta(|meta| {
        if !meta.path.is_ident("tag") {
          return Err(meta.error("expected `tag = N`"));
        }

        let number: LitInt = meta.value()?.parse()?;

        match tag.replace(number.base10_parse::<u8>()?) {
          Some(_) => Err(meta.error("a variant has one tag")),
          None => Ok(()),
        }
      })?;
    }

    let Some(tag) = tag else {
      return Err(Error::new_spanned(
        &variant.ident,
        "an archived variant needs `#[archived(tag = N)]`, its digest's number",
      ));
    };
    let fields: Option<ArchivedFields> = match &variant.fields {
      Fields::Unit => None,
      fields => Some(ArchivedFields::read(fields)?),
    };

    Ok(Self {
      name: variant.ident.unraw().to_string(),
      ident: variant.ident.clone(),
      tag,
      fields,
    })
  }

  pub(crate) fn get_ident(&self) -> &Ident {
    &self.ident
  }

  /// The match arm writing this variant into `writer`.
  pub(crate) fn expand_write(&self) -> TokenStream {
    let ident: &Ident = &self.ident;
    let name: &str = &self.name;
    let tag: u8 = self.tag;

    match &self.fields {
      None => quote! {
          Self::#ident => {
              writer.begin_variant(#name, #tag);
              writer.end_variant();
          }
      },
      Some(fields) => {
        let bindings: TokenStream = fields.expand_bindings();
        let write: TokenStream = fields.expand_write();

        quote! {
            Self::#ident #bindings => {
                writer.begin_variant(#name, #tag);
                #write
                writer.end_variant();
            }
        }
      }
    }
  }

  /// The match arm reading this variant's payload from `reader`, for `owner`.
  pub(crate) fn expand_read(&self, owner: &str) -> TokenStream {
    let ident: &Ident = &self.ident;
    let name: &str = &self.name;

    match &self.fields {
      None => quote! { #name => Self::#ident, },
      Some(fields) => {
        let read: TokenStream = fields.expand_read(owner, &quote! { Self::#ident });

        quote! { #name => #read, }
      }
    }
  }
}
