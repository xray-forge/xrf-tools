use proc_macro2::Ident;
use syn::ext::IdentExt;
use syn::{Error, Fields, LitStr, Variant};

/// Fieldless variant and the text it is written and read as.
pub(crate) struct TextVariant {
  pub name: Ident,
  pub text: String,
}

impl TextVariant {
  /// Reads a variant, with the text of its `#[display("text")]`, or its name without one.
  pub(crate) fn read(variant: &Variant) -> syn::Result<Self> {
    if !matches!(variant.fields, Fields::Unit) {
      return Err(Error::new_spanned(
        &variant.fields,
        "only fieldless variants are supported",
      ));
    }

    let mut texts = variant
      .attrs
      .iter()
      .filter(|attribute| attribute.path().is_ident("display"));
    let text: String = match texts.next() {
      Some(attribute) => attribute.parse_args::<LitStr>()?.value(),
      None => variant.ident.unraw().to_string(),
    };

    if let Some(duplicate) = texts.next() {
      return Err(Error::new_spanned(duplicate, "duplicate #[display] attribute"));
    }

    Ok(Self {
      name: variant.ident.clone(),
      text,
    })
  }
}
