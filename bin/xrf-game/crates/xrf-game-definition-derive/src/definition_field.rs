use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{Error, Field, LitStr, Type, TypePath};

use crate::definition_help::read_help;
use crate::definition_literal::DefinitionLiteral;

/// A field's `#[field(..)]`, each key as given.
#[derive(Default)]
struct FieldAttribute {
  default: Option<DefinitionLiteral>,
  min: Option<DefinitionLiteral>,
  max: Option<DefinitionLiteral>,
  above: Option<DefinitionLiteral>,
  below: Option<DefinitionLiteral>,
  unit: Option<LitStr>,
}

/// Describes one field of a definition: its schema, from its name, doc, type and `#[field(..)]`.
pub(crate) fn describe_field(field: &Field) -> syn::Result<TokenStream> {
  let model: TokenStream = quote!(::xrf_game_definition);
  let ident: &Ident = field.ident.as_ref().expect("named fields");
  let name: String = ident.unraw().to_string();
  let help: LitStr = read_help(&field.attrs, field)?;
  let ty: &Type = &field.ty;
  let FieldAttribute {
    default,
    min,
    max,
    above,
    below,
    unit,
  } = read_attribute(field)?;
  let mut schema: TokenStream = quote!(#model::DefinitionFieldSchema::new::<#ty>(#name, #help));

  if let Some(default) = default {
    if is_wrapped(ty) {
      return Err(Error::new_spanned(
        field,
        "`default` is a plain value's: an `Option` left out is unset and a `Vec` empty",
      ));
    }

    let text: LitStr = LitStr::new(&default.format_text()?, Span::call_site());

    schema.extend(quote!(.with_default::<#ty>(#text)));
  }

  if let Some(unit) = unit {
    schema.extend(quote!(.with_unit(#unit)));
  }

  if min.is_some() || max.is_some() || above.is_some() || below.is_some() {
    let min: TokenStream = expand_bound(field, min, above)?;
    let max: TokenStream = expand_bound(field, max, below)?;

    schema.extend(quote!(.with_bounds(#model::DefinitionBounds { min: #min, max: #max })));
  }

  Ok(schema)
}

/// Writes one end of a field's bounds: `included`, or `excluded` for one the number may not reach.
fn expand_bound(
  field: &Field,
  included: Option<DefinitionLiteral>,
  excluded: Option<DefinitionLiteral>,
) -> syn::Result<TokenStream> {
  Ok(match (included, excluded) {
    (Some(_), Some(_)) => {
      return Err(Error::new_spanned(
        field,
        "`min` and `above`, or `max` and `below`, bound one end: one of them",
      ));
    }
    (Some(bound), None) => {
      let bound: TokenStream = bound.expand_number()?;

      quote!(::std::ops::Bound::Included(#bound))
    }
    (None, Some(bound)) => {
      let bound: TokenStream = bound.expand_number()?;

      quote!(::std::ops::Bound::Excluded(#bound))
    }
    (None, None) => quote!(::std::ops::Bound::Unbounded),
  })
}

/// Reads `#[field(..)]`; no key is given where there is none.
fn read_attribute(field: &Field) -> syn::Result<FieldAttribute> {
  let mut attribute: FieldAttribute = FieldAttribute::default();

  for attr in field.attrs.iter().filter(|attr| attr.path().is_ident("field")) {
    attr.parse_nested_meta(|meta| {
      if meta.path.is_ident("unit") {
        attribute.unit = Some(meta.value()?.parse()?);

        return Ok(());
      }

      let key: &mut Option<DefinitionLiteral> = if meta.path.is_ident("default") {
        &mut attribute.default
      } else if meta.path.is_ident("min") {
        &mut attribute.min
      } else if meta.path.is_ident("max") {
        &mut attribute.max
      } else if meta.path.is_ident("above") {
        &mut attribute.above
      } else if meta.path.is_ident("below") {
        &mut attribute.below
      } else {
        return Err(
          meta.error("expected `default = ..`, `min = ..`, `max = ..`, `above = ..`, `below = ..` or `unit = \"..\"`"),
        );
      };

      *key = Some(meta.value()?.parse()?);

      Ok(())
    })?;
  }

  Ok(attribute)
}

/// Whether `ty` is an `Option` or a `Vec`.
fn is_wrapped(ty: &Type) -> bool {
  matches!(ty, Type::Path(TypePath { qself: None, path, .. }) if path
    .segments
    .last()
    .is_some_and(|segment| segment.ident == "Option" || segment.ident == "Vec"))
}
