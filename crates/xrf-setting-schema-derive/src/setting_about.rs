use syn::{Attribute, Expr, ExprLit, Lit, Meta};

/// Returns the doc comment among `attrs` as one line, or `None` when there is none.
pub(crate) fn read_about(attrs: &[Attribute]) -> Option<String> {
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

  (!lines.is_empty()).then(|| lines.join(" "))
}
