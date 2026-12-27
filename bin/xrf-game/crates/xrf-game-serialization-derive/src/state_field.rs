use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::meta::ParseNestedMeta;
use syn::{Error, Field, LitStr, Path, Type};

use crate::state_field_kind::StateFieldKind;
use crate::state_missing::StateMissing;
use crate::state_type::StateType;

/// Named field of a serialized type, with its attributes.
pub(crate) struct StateField {
  ident: Ident,
  /// Field's name in a save, without `r#`.
  name: String,
  ty: Type,
  kind: StateFieldKind,
  missing: StateMissing,
  /// Whether `#[state(bytes)]` marks the field as a byte blob rather than a list of numbers.
  is_bytes: bool,
  /// Names in older saves, from `#[state(renamed_from = "old")]`.
  renamed_from: Vec<String>,
}

impl StateField {
  /// Reads `field` and its `#[state(...)]` attributes.
  pub(crate) fn read(field: &Field) -> syn::Result<Self> {
    let Some(ident) = field.ident.clone() else {
      return Err(Error::new_spanned(field, "only named fields are serialized"));
    };
    let mut kind: Option<StateFieldKind> = None;
    let mut missing: StateMissing = StateMissing::Default;
    let mut is_bytes: bool = false;
    let mut renamed_from: Vec<String> = Vec::new();

    for attribute in field
      .attrs
      .iter()
      .filter(|attribute| attribute.path().is_ident("state"))
    {
      attribute.parse_nested_meta(|meta| {
        let read: StateFieldKind = if meta.path.is_ident("transient") {
          Self::read_reason(&meta)?;
          StateFieldKind::Transient
        } else if meta.path.is_ident("derived") {
          Self::read_reason(&meta)?;
          StateFieldKind::Derived
        } else if meta.path.is_ident("default") {
          let path: LitStr = meta.value()?.parse()?;

          missing = StateMissing::With(path.parse::<Path>()?);

          return Ok(());
        } else if meta.path.is_ident("required") {
          missing = StateMissing::Refused;

          return Ok(());
        } else if meta.path.is_ident("bytes") {
          is_bytes = true;

          return Ok(());
        } else if meta.path.is_ident("renamed_from") {
          let name: LitStr = meta.value()?.parse()?;

          renamed_from.push(name.value());

          return Ok(());
        } else {
          return Err(meta.error("expected `transient`, `derived`, `default`, `required`, `bytes` or `renamed_from`"));
        };

        match kind.replace(read) {
          Some(_) => Err(meta.error("a field has one kind")),
          None => Ok(()),
        }
      })?;
    }

    let kind: StateFieldKind = kind.unwrap_or(StateFieldKind::Saved);

    if kind != StateFieldKind::Saved && matches!(missing, StateMissing::Refused) {
      return Err(Error::new_spanned(&ident, "only a saved field can be required"));
    }

    if is_bytes && !matches!(kind, StateFieldKind::Saved | StateFieldKind::Derived) {
      return Err(Error::new_spanned(&ident, "only a written field can be bytes"));
    }

    if !renamed_from.is_empty() && kind != StateFieldKind::Saved {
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

  /// Expands the field's binding in a pattern that names every field, `name: _` for a transient one.
  pub(crate) fn expand_binding(&self) -> TokenStream {
    let ident: &Ident = &self.ident;

    match self.kind {
      StateFieldKind::Transient => quote! { #ident: _ },
      _ => quote! { #ident },
    }
  }

  /// Writes the field, bound by [`StateField::expand_binding`], into `writer`.
  pub(crate) fn expand_write(&self) -> TokenStream {
    let name: &str = &self.name;

    match self.kind {
      StateFieldKind::Saved => {
        let value: TokenStream = self.expand_value_write();

        quote! {
            writer.write_field(#name);
            #value
        }
      }
      StateFieldKind::Derived => {
        let serialization: TokenStream = StateType::get_crate_path();
        let value: TokenStream = self.expand_value_write();

        quote! {
            if #serialization::StateWriter::is_digest(writer) {
                writer.write_field(#name);
                #value
            }
        }
      }
      StateFieldKind::Transient => TokenStream::new(),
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

  /// Expands the match arm that reads a saved field's value into its slot, for the type `owner`.
  pub(crate) fn expand_arm(&self, owner: &str) -> Option<TokenStream> {
    let slot: Ident = self.get_slot();
    let name: &str = &self.name;
    let renamed_from: &[String] = &self.renamed_from;
    let serialization: TokenStream = StateType::get_crate_path();
    let value: TokenStream = match self.is_bytes {
      true => quote! { reader.read_bytes()? },
      false => quote! { #serialization::StateSerialize::read(reader)? },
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

  /// Expands the field's initializer: the slot's value, or the default of a field that is missing or never saved.
  pub(crate) fn expand_value(&self, owner: &str) -> TokenStream {
    let ident: &Ident = &self.ident;
    let slot: Ident = self.get_slot();
    let name: &str = &self.name;

    let value: TokenStream = match (self.is_saved(), &self.missing) {
      (true, StateMissing::Default) => quote! { reader.take_field(#owner, #name, #slot)? },
      (true, StateMissing::With(path)) => quote! {
          match #slot {
              ::core::option::Option::Some(value) => value,
              ::core::option::Option::None => reader.default_field(#owner, #name, #path)?,
          }
      },
      (true, StateMissing::Refused) => quote! {
          match #slot {
              ::core::option::Option::Some(value) => value,
              ::core::option::Option::None => {
                  return ::core::result::Result::Err(reader.refuse_missing(#owner, #name));
              }
          }
      },
      (false, StateMissing::With(path)) => quote! { #path() },
      (false, _) => quote! { ::core::default::Default::default() },
    };

    quote! { #ident: #value }
  }

  /// Expands the writing of the bound value, as bytes for a blob and through `StateSerialize` otherwise.
  fn expand_value_write(&self) -> TokenStream {
    let ident: &Ident = &self.ident;
    let serialization: TokenStream = StateType::get_crate_path();

    match self.is_bytes {
      true => quote! { #serialization::StateWriter::write_bytes(writer, #ident); },
      false => quote! { #serialization::StateSerialize::write(#ident, writer); },
    }
  }

  fn is_saved(&self) -> bool {
    self.kind == StateFieldKind::Saved
  }

  fn get_slot(&self) -> Ident {
    format_ident!("read_{}", self.name)
  }

  /// Checks that a kind's attribute gives a reason that is not empty.
  fn read_reason(meta: &ParseNestedMeta<'_>) -> syn::Result<()> {
    let reason: LitStr = meta.value()?.parse()?;

    match reason.value().trim().is_empty() {
      true => Err(Error::new_spanned(reason, "say why the field is not saved")),
      false => Ok(()),
    }
  }
}
