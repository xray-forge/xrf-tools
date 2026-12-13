use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::meta::ParseNestedMeta;
use syn::{Error, Field, LitStr, Path, Type};

use crate::archived_field_kind::ArchivedFieldKind;
use crate::archived_missing::ArchivedMissing;

/// One named field, what it is to a save and the digest, and what it reads as when a save lacks it.
pub(crate) struct ArchivedField {
  ident: Ident,
  /// Its name in a save, the field's without `r#`.
  name: String,
  ty: Type,
  kind: ArchivedFieldKind,
  missing: ArchivedMissing,
  /// Whether it is a byte blob, `#[archived(bytes)]`, written whole as bytes rather than a list of numbers.
  is_bytes: bool,
  /// Names it had in older saves, `#[archived(renamed_from = "old")]`, read as its own.
  renamed_from: Vec<String>,
}

impl ArchivedField {
  /// Reads `field` and its `#[archived(...)]` attributes.
  pub(crate) fn read(field: &Field) -> syn::Result<Self> {
    let Some(ident) = field.ident.clone() else {
      return Err(Error::new_spanned(field, "only named fields are archived"));
    };
    let mut kind: Option<ArchivedFieldKind> = None;
    let mut missing: ArchivedMissing = ArchivedMissing::Default;
    let mut is_bytes: bool = false;
    let mut renamed_from: Vec<String> = Vec::new();

    for attribute in field
      .attrs
      .iter()
      .filter(|attribute| attribute.path().is_ident("archived"))
    {
      attribute.parse_nested_meta(|meta| {
        let read: ArchivedFieldKind = if meta.path.is_ident("transient") {
          Self::read_reason(&meta)?;
          ArchivedFieldKind::Transient
        } else if meta.path.is_ident("derived") {
          Self::read_reason(&meta)?;
          ArchivedFieldKind::Derived
        } else if meta.path.is_ident("handle") {
          ArchivedFieldKind::Handle
        } else if meta.path.is_ident("default") {
          let path: LitStr = meta.value()?.parse()?;

          missing = ArchivedMissing::With(path.parse::<Path>()?);

          return Ok(());
        } else if meta.path.is_ident("required") {
          missing = ArchivedMissing::Refused;

          return Ok(());
        } else if meta.path.is_ident("bytes") {
          is_bytes = true;

          return Ok(());
        } else if meta.path.is_ident("renamed_from") {
          let name: LitStr = meta.value()?.parse()?;

          renamed_from.push(name.value());

          return Ok(());
        } else {
          return Err(
            meta.error("expected `transient`, `derived`, `handle`, `default`, `required`, `bytes` or `renamed_from`"),
          );
        };

        match kind.replace(read) {
          Some(_) => Err(meta.error("a field has one kind")),
          None => Ok(()),
        }
      })?;
    }

    let kind: ArchivedFieldKind = kind.unwrap_or(ArchivedFieldKind::Saved);

    if kind != ArchivedFieldKind::Saved && matches!(missing, ArchivedMissing::Refused) {
      return Err(Error::new_spanned(&ident, "only a saved field can be required"));
    }

    if is_bytes && !matches!(kind, ArchivedFieldKind::Saved | ArchivedFieldKind::Derived) {
      return Err(Error::new_spanned(&ident, "only a written field can be bytes"));
    }

    if !renamed_from.is_empty() && kind != ArchivedFieldKind::Saved {
      return Err(Error::new_spanned(
        &ident,
        "only a saved field is read back under an old name",
      ));
    }

    Ok(Self {
      name: ident.unraw().to_string(),
      ident,
      ty: field.ty.clone(),
      kind,
      missing,
      is_bytes,
      renamed_from,
    })
  }

  /// Its binding in a pattern naming every field, `name: _` for a field nothing writes.
  pub(crate) fn expand_binding(&self) -> TokenStream {
    let ident: &Ident = &self.ident;

    match self.kind {
      ArchivedFieldKind::Transient => quote! { #ident: _ },
      _ => quote! { #ident },
    }
  }

  /// Writes the field, bound by [`ArchivedField::expand_binding`], into `writer`.
  pub(crate) fn expand_write(&self) -> TokenStream {
    let ident: &Ident = &self.ident;
    let name: &str = &self.name;

    match self.kind {
      ArchivedFieldKind::Saved => {
        let value: TokenStream = self.expand_value_write();

        quote! {
            writer.write_field(#name);
            #value
        }
      }
      ArchivedFieldKind::Derived => {
        let value: TokenStream = self.expand_value_write();

        quote! {
            if ::xrf_game_objects::StateWriter::is_digest(writer) {
                writer.write_field(#name);
                #value
            }
        }
      }
      ArchivedFieldKind::Handle => quote! {
          if ::xrf_game_objects::StateWriter::is_digest(writer) {
              writer.write_field(#name);
              ::xrf_game_objects::Archived::write(&::core::option::Option::is_some(#ident), writer);
          }
      },
      ArchivedFieldKind::Transient => TokenStream::new(),
    }
  }

  /// Declares the slot a saved field's value is read into.
  pub(crate) fn expand_slot(&self) -> Option<TokenStream> {
    let slot: Ident = self.get_slot();
    let ty: &Type = &self.ty;

    self.is_saved().then(|| {
      quote! {
          let mut #slot: ::core::option::Option<#ty> = ::core::option::Option::None;
      }
    })
  }

  /// The match arm reading a saved field's value into its slot, for `owner`.
  pub(crate) fn expand_arm(&self, owner: &str) -> Option<TokenStream> {
    let slot: Ident = self.get_slot();
    let name: &str = &self.name;
    let renamed_from: &[String] = &self.renamed_from;
    let value: TokenStream = match self.is_bytes {
      true => quote! { reader.read_bytes()? },
      false => quote! { ::xrf_game_objects::Archived::read(reader)? },
    };

    self.is_saved().then(|| {
      quote! {
          #name #(| #renamed_from)* => {
              if #slot.is_some() {
                  return ::core::result::Result::Err(reader.refuse_repeated(#owner, #name));
              }

              #slot = ::core::option::Option::Some(#value);
          }
      }
    })
  }

  /// The field's initializer once the struct is read: its slot's value, or what a missing one reads as.
  pub(crate) fn expand_value(&self, owner: &str) -> TokenStream {
    let ident: &Ident = &self.ident;
    let slot: Ident = self.get_slot();
    let name: &str = &self.name;

    let value: TokenStream = match (self.is_saved(), &self.missing) {
      (true, ArchivedMissing::Default) => quote! { reader.take_field(#owner, #name, #slot)? },
      (true, ArchivedMissing::With(path)) => quote! {
          match #slot {
              ::core::option::Option::Some(value) => value,
              ::core::option::Option::None => reader.default_field(#owner, #name, #path)?,
          }
      },
      (true, ArchivedMissing::Refused) => quote! {
          match #slot {
              ::core::option::Option::Some(value) => value,
              ::core::option::Option::None => {
                  return ::core::result::Result::Err(reader.refuse_missing(#owner, #name));
              }
          }
      },
      (false, ArchivedMissing::With(path)) => quote! { #path() },
      (false, _) => quote! { ::core::default::Default::default() },
    };

    quote! { #ident: #value }
  }

  /// Writes the bound field's value: whole as bytes for a blob, else as its type writes itself.
  fn expand_value_write(&self) -> TokenStream {
    let ident: &Ident = &self.ident;

    match self.is_bytes {
      true => quote! { ::xrf_game_objects::StateWriter::write_bytes(writer, #ident); },
      false => quote! { ::xrf_game_objects::Archived::write(#ident, writer); },
    }
  }

  fn is_saved(&self) -> bool {
    self.kind == ArchivedFieldKind::Saved
  }

  fn get_slot(&self) -> Ident {
    format_ident!("read_{}", self.name)
  }

  /// Reads the reason a kind's attribute gives, which must say something.
  fn read_reason(meta: &ParseNestedMeta<'_>) -> syn::Result<()> {
    let reason: LitStr = meta.value()?.parse()?;

    match reason.value().trim().is_empty() {
      true => Err(Error::new_spanned(reason, "say why the field is not saved")),
      false => Ok(()),
    }
  }
}
