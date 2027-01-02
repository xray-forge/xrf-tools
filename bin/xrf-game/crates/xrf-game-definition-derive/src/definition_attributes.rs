use proc_macro2::Ident;
use syn::{DeriveInput, Type};

/// What `#[definition(..)]` says of a struct.
#[derive(Default)]
pub(crate) struct DefinitionAttributes {
  /// `kind = ..`: kind of the definitions that read into it, `None` for a part.
  pub(crate) kind: Option<Type>,
  /// `event = ..`: field that names the event whose fields its conditions and actions may name.
  pub(crate) event: Option<Ident>,
}

impl DefinitionAttributes {
  pub(crate) fn read(input: &DeriveInput) -> syn::Result<Self> {
    let mut attributes: Self = Self::default();

    for attr in input.attrs.iter().filter(|attr| attr.path().is_ident("definition")) {
      attr.parse_nested_meta(|meta| {
        if meta.path.is_ident("kind") {
          attributes.kind = Some(meta.value()?.parse()?);
        } else if meta.path.is_ident("event") {
          attributes.event = Some(meta.value()?.parse()?);
        } else {
          return Err(meta.error("expected `kind = ..` or `event = ..`"));
        }

        Ok(())
      })?;
    }

    Ok(attributes)
  }
}
