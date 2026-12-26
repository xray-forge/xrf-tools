use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{Error, LitInt, LitStr, Variant};

use crate::archived_payload::ArchivedPayload;

/// Variant of an archived enum: a save writes its name, and the digest its fixed tag.
pub(crate) struct ArchivedVariant {
  ident: Ident,
  name: String,
  pub(crate) tag: u8,
  payload: ArchivedPayload,
  /// Names in older saves, from `#[archived(renamed_from = "old")]`.
  renamed_from: Vec<String>,
}

impl ArchivedVariant {
  /// Reads `variant`, which must have `#[archived(tag = N)]` so the digest never depends on declaration order.
  pub(crate) fn read(variant: &Variant) -> syn::Result<Self> {
    let mut tag: Option<u8> = None;
    let mut renamed_from: Vec<String> = Vec::new();

    for attribute in variant
      .attrs
      .iter()
      .filter(|attribute| attribute.path().is_ident("archived"))
    {
      attribute.parse_nested_meta(|meta| {
        if meta.path.is_ident("renamed_from") {
          let name: LitStr = meta.value()?.parse()?;

          renamed_from.push(name.value());

          return Ok(());
        }

        if !meta.path.is_ident("tag") {
          return Err(meta.error("expected `tag = N` or `renamed_from = \"old\"`"));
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
    let payload: ArchivedPayload = ArchivedPayload::read(&variant.fields)?;

    Ok(Self {
      name: variant.ident.unraw().to_string(),
      ident: variant.ident.clone(),
      tag,
      payload,
      renamed_from,
    })
  }

  pub(crate) fn get_ident(&self) -> &Ident {
    &self.ident
  }

  /// Expands the match arm that writes this variant into `writer`.
  pub(crate) fn expand_write(&self) -> TokenStream {
    let ident: &Ident = &self.ident;
    let name: &str = &self.name;
    let tag: u8 = self.tag;
    let bindings: TokenStream = self.payload.expand_bindings();
    let write: TokenStream = self.payload.expand_write();

    quote! {
        Self::#ident #bindings => {
            writer.begin_variant(#name, #tag);
            #write
            writer.end_variant();
        }
    }
  }

  /// Expands the match arm that reads this variant's payload from `reader`, for the type `owner`.
  pub(crate) fn expand_read(&self, owner: &str) -> TokenStream {
    let ident: &Ident = &self.ident;
    let name: &str = &self.name;
    let renamed_from: &[String] = &self.renamed_from;
    let read: TokenStream = self.payload.expand_read(owner, &quote! { Self::#ident });

    quote! { #name #(| #renamed_from)* => #read, }
  }
}
