use proc_macro2::Ident;
use syn::{Attribute, Error};

use crate::parameter_binding::{ParameterBinding, require_bare};

/// What a parameters struct's field declares: one binding, or a run of them included as a struct (`#[include]`).
pub(crate) enum ParameterField {
  Binding(ParameterBinding),
  Included,
}

impl ParameterField {
  /// What a field's attributes declare it, a second kind refused rather than dropped unread.
  pub(crate) fn read(attrs: &[Attribute], ident: &Ident) -> syn::Result<Self> {
    let mut field: Option<Self> = None;

    for attr in attrs {
      let found: Option<Self> = if attr.path().is_ident("include") {
        require_bare(attr)?;
        Some(Self::Included)
      } else {
        ParameterBinding::parse(attr)?.map(Self::Binding)
      };

      if let Some(found) = found {
        if field.is_some() {
          return Err(Error::new_spanned(
            attr,
            "a field is one binding, or one included struct",
          ));
        }

        field = Some(found);
      }
    }

    field.ok_or_else(|| {
      Error::new_spanned(
        ident,
        "a parameter is `#[uniform]`, `#[storage]`, `#[texture(..)]`, `#[storage_texture(..)]`, `#[sampler(..)]`, \
         `#[acceleration_structure]` or `#[include]`",
      )
    })
  }
}
