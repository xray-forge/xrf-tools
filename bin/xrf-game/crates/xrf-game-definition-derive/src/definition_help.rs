use proc_macro2::Span;
use quote::ToTokens;
use syn::{Attribute, Error, Expr, ExprLit, Lit, LitStr, Meta};

/// Reads the doc comment among `attrs` as one line of help, its lines joined by spaces; refused, at `item`, where there
/// is none.
pub(crate) fn read_help(attrs: &[Attribute], item: impl ToTokens) -> syn::Result<LitStr> {
  let lines: Vec<String> = attrs
    .iter()
    .filter(|attr| attr.path().is_ident("doc"))
    .filter_map(|attr| match &attr.meta {
      Meta::NameValue(pair) => match &pair.value {
        Expr::Lit(ExprLit {
          lit: Lit::Str(line), ..
        }) => Some(line.value().trim().to_owned()),
        _ => None,
      },
      _ => None,
    })
    .filter(|line| !line.is_empty())
    .collect();

  if lines.is_empty() {
    return Err(Error::new_spanned(item, "its doc comment is its help: `/// ..`"));
  }

  Ok(LitStr::new(&lines.join(" "), Span::call_site()))
}
