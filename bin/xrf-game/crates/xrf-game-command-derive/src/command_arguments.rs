use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{
  Attribute, Data, DataStruct, DeriveInput, Error, Expr, ExprLit, Field, Fields, Lit, LitStr, Meta, Type, TypePath,
};

/// Expands `#[derive(CommandArguments)]`, describing each named field, in order, as one argument.
pub(crate) fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
  let name: &Ident = &input.ident;

  if !input.generics.params.is_empty() {
    return Err(Error::new_spanned(
      &input.generics,
      "`CommandArguments` cannot be derived for a generic type",
    ));
  }

  let Data::Struct(DataStruct {
    fields: Fields::Named(fields),
    ..
  }) = &input.data
  else {
    return Err(Error::new_spanned(
      name,
      "`CommandArguments` can only be derived for a struct with named fields, `{}` for none",
    ));
  };

  refuse_serde_rename(&input.attrs, "an argument")?;

  let count: usize = fields.named.len();
  let arguments: Vec<TokenStream> = fields
    .named
    .iter()
    .enumerate()
    .map(|(index, field)| describe_field(field, index + 1 == count))
    .collect::<syn::Result<_>>()?;

  Ok(quote! {
    impl ::xrf_game_command::CommandArguments for #name {
      fn describe() -> ::std::vec::Vec<::xrf_game_command::CommandArgument> {
        ::std::vec![#(#arguments),*]
      }
    }
  })
}

/// Shape of a field's type without its `Option` or `Vec`.
pub(crate) enum Shape<'a> {
  /// `bool`.
  Switch,
  /// Whole number type, whose range is the default bounds.
  Whole(&'a Type),
  /// `f32` or `f64`, whose range is the default bounds.
  Real(&'a Type),
  /// `String`.
  Text,
  /// `[f32; 3]` or `[f64; 3]`, whose element range is the default bounds.
  Point(&'a Type),
  /// Any other type, valid only with `choice`.
  Other,
}

/// Keys of a field's `#[argument(..)]`.
#[derive(Default)]
struct ArgumentAttribute {
  is_choice: bool,
  is_keyword: bool,
  is_named: bool,
  is_rest: bool,
  is_unlisted: bool,
  supplied: Option<Expr>,
  min: Option<Expr>,
  max: Option<Expr>,
  above: Option<Expr>,
  below: Option<Expr>,
  most: Option<Expr>,
  usage: Option<LitStr>,
}

/// Describes `field` as an argument: its name, its doc as the help, its kind and its presence.
fn describe_field(field: &Field, is_last: bool) -> syn::Result<TokenStream> {
  let model: TokenStream = quote!(::xrf_game_command);
  let ident: &Ident = field.ident.as_ref().expect("named fields");
  let name: String = ident.unraw().to_string();
  let help: LitStr = read_help(field, "an argument")?;
  let attribute: ArgumentAttribute = read_attribute(field)?;

  refuse_serde_rename(&field.attrs, "an argument")?;

  let (presence, inner): (&str, &Type) = match (find_wrapped(&field.ty, "Option"), find_wrapped(&field.ty, "Vec")) {
    (Some(inner), _) => ("Optional", inner),
    (None, Some(inner)) => ("Repeated", inner),
    (None, None) => ("Required", &field.ty),
  };
  let shape: Shape<'_> = read_shape(inner);
  let is_bounded: bool =
    attribute.min.is_some() || attribute.max.is_some() || attribute.above.is_some() || attribute.below.is_some();
  let is_text_keyed: bool = attribute.most.is_some() || attribute.supplied.is_some() || attribute.is_rest;
  let refuse = |message: &str| Err(Error::new_spanned(field, message));

  if attribute.is_choice && (is_bounded || is_text_keyed || attribute.is_keyword) {
    return refuse("`choice` takes no bounds, `most`, `supplied`, `rest` or `keyword` beside it");
  }

  if is_bounded && !matches!(shape, Shape::Whole(_) | Shape::Real(_) | Shape::Point(_)) {
    return refuse("`min`, `max`, `above` and `below` bound a number or a point");
  }

  if (attribute.min.is_some() && attribute.above.is_some()) || (attribute.max.is_some() && attribute.below.is_some()) {
    return refuse("`min` and `above`, or `max` and `below`, bound one end: one of them");
  }

  if is_text_keyed && !matches!(shape, Shape::Text) {
    return refuse("`most`, `supplied` and `rest` are a `String`'s");
  }

  if attribute.is_keyword && !matches!(shape, Shape::Switch) {
    return refuse("`keyword` is a `bool`'s");
  }

  if attribute.is_named && (attribute.is_keyword || attribute.is_rest || matches!(shape, Shape::Point(_))) {
    return refuse("`named` is an argument's of one word");
  }

  let presence: &str = if attribute.is_keyword {
    if presence != "Required" {
      return refuse("a keyword is a plain `bool`, false when left out");
    }

    "Optional"
  } else {
    presence
  };

  let kind: TokenStream = match shape {
    _ if attribute.is_choice => {
      if !matches!(shape, Shape::Other) {
        return refuse("`choice` is a unit enum's, which serde reads by name");
      }

      quote!(#model::CommandKind::of_choice::<#inner>())
    }
    Shape::Other => {
      return refuse(
        "an argument is a `bool`, a whole or real number, a `String`, an `[f32; 3]` point, or a unit enum marked \
         `#[argument(choice)]`, each optionally in an `Option` or a `Vec`",
      );
    }
    Shape::Switch if attribute.is_keyword => quote!(#model::CommandKind::Flag),
    Shape::Switch => quote!(#model::CommandKind::Switch),
    // An open end becomes the next whole number inside it.
    Shape::Whole(ty) => {
      let min: TokenStream = match (&attribute.min, &attribute.above) {
        (Some(min), _) => quote!((#min) as i128),
        (None, Some(above)) => quote!((#above) as i128 + 1),
        (None, None) => quote!(<#ty>::MIN as i128),
      };
      let max: TokenStream = match (&attribute.max, &attribute.below) {
        (Some(max), _) => quote!((#max) as i128),
        (None, Some(below)) => quote!((#below) as i128 - 1),
        (None, None) => quote!(<#ty>::MAX as i128),
      };

      quote!(#model::CommandKind::of_whole(#min, #max))
    }
    Shape::Real(ty) | Shape::Point(ty) => {
      let end = |closed: &Option<Expr>, open: &Option<Expr>| match (closed, open) {
        (Some(end), _) => quote!(#model::CommandRealEnd::Closed(f64::from(#end))),
        (None, Some(end)) => quote!(#model::CommandRealEnd::Open(f64::from(#end))),
        (None, None) => quote!(#model::CommandRealEnd::Undeclared),
      };
      let min: TokenStream = end(&attribute.min, &attribute.above);
      let max: TokenStream = end(&attribute.max, &attribute.below);
      let is_single: bool = matches!(ty, Type::Path(path) if path.path.is_ident("f32"));
      let bounds: TokenStream = quote! {
        #model::CommandRealBounds {
          min: #min,
          max: #max,
          is_single: #is_single,
        }
      };

      if matches!(shape, Shape::Point(_)) {
        quote!(#model::CommandKind::Point(#bounds))
      } else {
        quote!(#model::CommandKind::Real(#bounds))
      }
    }
    Shape::Text => {
      if attribute.is_rest && attribute.supplied.is_some() {
        return refuse("`rest` and `supplied` are two kinds: one of them");
      }

      if attribute.is_rest && (presence == "Repeated" || !is_last) {
        return refuse("`rest` is the last argument, never repeated: it takes the rest of the line");
      }

      let most = |default: TokenStream| {
        attribute.most.as_ref().map_or(default, |most| {
          quote! {{
            let most: usize = #most;

            most
          }}
        })
      };

      if let Some(list) = &attribute.supplied {
        let most: TokenStream = most(quote!(#model::CommandKind::LONGEST_WORD));

        quote!(#model::CommandKind::Supplied { list: #list, most: #most })
      } else if attribute.is_rest {
        let most: TokenStream = most(quote!(#model::CommandKind::LONGEST_REST));

        quote!(#model::CommandKind::Rest { most: #most })
      } else {
        let most: TokenStream = most(quote!(#model::CommandKind::LONGEST_WORD));

        quote!(#model::CommandKind::Text { most: #most })
      }
    }
  };

  let presence: Ident = Ident::new(presence, proc_macro2::Span::call_site());
  let usage: TokenStream = match &attribute.usage {
    Some(usage) => quote!(.with_usage(#usage)),
    None => TokenStream::new(),
  };
  let unlisted: TokenStream = if attribute.is_unlisted {
    quote!(.into_unlisted())
  } else {
    TokenStream::new()
  };
  let named: TokenStream = if attribute.is_named {
    quote!(.into_named())
  } else {
    TokenStream::new()
  };

  Ok(quote! {
    #model::CommandArgument::new(#name, #help, #kind, #model::CommandPresence::#presence)#usage #unlisted #named
  })
}

/// Reads a field's doc comment as one line of help, its lines trimmed and joined by spaces.
///
/// # Errors
///
/// Refuses a field without a doc, named by `noun` (`an argument`).
pub(crate) fn read_help(field: &Field, noun: &str) -> syn::Result<LitStr> {
  let lines: Vec<String> = field
    .attrs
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
    return Err(Error::new_spanned(
      field,
      format!("{noun}'s doc comment is its help: `/// ..`"),
    ));
  }

  Ok(LitStr::new(&lines.join(" "), proc_macro2::Span::call_site()))
}

/// Reads a field's `#[argument(..)]`, empty when the field has none.
///
/// Keys are `choice`, `keyword`, `named`, `rest`, `unlisted`, `supplied = ..`, `min = ..`, `max = ..`, `above = ..`,
/// `below = ..`, `most = ..` and `usage = ".."`.
fn read_attribute(field: &Field) -> syn::Result<ArgumentAttribute> {
  let attrs: Vec<&Attribute> = field
    .attrs
    .iter()
    .filter(|attr| attr.path().is_ident("argument"))
    .collect();
  let mut attribute: ArgumentAttribute = ArgumentAttribute::default();

  let attr: &Attribute = match attrs.as_slice() {
    [] => return Ok(attribute),
    [attr] => attr,
    [_, extra, ..] => return Err(Error::new_spanned(extra, "a field takes one `#[argument(..)]`")),
  };

  attr.parse_nested_meta(|meta| {
    if meta.path.is_ident("choice") {
      attribute.is_choice = true;
    } else if meta.path.is_ident("keyword") {
      attribute.is_keyword = true;
    } else if meta.path.is_ident("named") {
      attribute.is_named = true;
    } else if meta.path.is_ident("rest") {
      attribute.is_rest = true;
    } else if meta.path.is_ident("unlisted") {
      attribute.is_unlisted = true;
    } else if meta.path.is_ident("supplied") {
      attribute.supplied = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("min") {
      attribute.min = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("max") {
      attribute.max = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("above") {
      attribute.above = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("below") {
      attribute.below = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("most") {
      attribute.most = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("usage") {
      attribute.usage = Some(meta.value()?.parse()?);
    } else {
      return Err(meta.error(
        "expected `choice`, `keyword`, `named`, `rest`, `unlisted`, `supplied = ..`, `min = ..`, `max = ..`, `above = ..`, \
         `below = ..`, `most = ..` or `usage = \"..\"`",
      ));
    }

    Ok(())
  })?;

  Ok(attribute)
}

/// Refuses a serde `rename` or `rename_all` among `attrs`, because values and help share the field's written name.
pub(crate) fn refuse_serde_rename(attrs: &[Attribute], noun: &str) -> syn::Result<()> {
  for attr in attrs.iter().filter(|attr| attr.path().is_ident("serde")) {
    attr.parse_nested_meta(|meta| {
      if meta.path.is_ident("rename") || meta.path.is_ident("rename_all") {
        return Err(meta.error(format!(
          "{noun} is named as its field is written: no serde `rename` or `rename_all`"
        )));
      }

      if meta.input.peek(syn::Token![=]) {
        // Skips another key's value so the next key parses.
        meta.value()?.parse::<Expr>()?;
      } else if meta.input.peek(syn::token::Paren) {
        let _nested: syn::parse::ParseBuffer<'_>;

        syn::parenthesized!(_nested in meta.input);
      }

      Ok(())
    })?;
  }

  Ok(())
}

/// Returns the `T` of `ty` when it is `wrapper<T>` (`Option`, `Vec`), else `None`.
pub(crate) fn find_wrapped<'a>(ty: &'a Type, wrapper: &str) -> Option<&'a Type> {
  let Type::Path(TypePath { qself: None, path, .. }) = ty else {
    return None;
  };
  let segment: &syn::PathSegment = path.segments.last().filter(|segment| segment.ident == wrapper)?;
  let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
    return None;
  };

  match arguments.args.first() {
    Some(syn::GenericArgument::Type(inner)) if arguments.args.len() == 1 => Some(inner),
    _ => None,
  }
}

/// Returns the shape of `ty` by its name: a Rust number type, `bool`, `String` or a three-element array of reals.
pub(crate) fn read_shape(ty: &Type) -> Shape<'_> {
  match ty {
    Type::Array(array) => {
      let is_three: bool =
        matches!(&array.len, Expr::Lit(ExprLit { lit: Lit::Int(length), .. }) if length.base10_digits() == "3");

      match read_shape(&array.elem) {
        Shape::Real(element) if is_three => Shape::Point(element),
        _ => Shape::Other,
      }
    }
    Type::Path(TypePath { qself: None, path, .. }) => {
      let Some(segment) = path.segments.last() else {
        return Shape::Other;
      };

      match segment.ident.to_string().as_str() {
        "bool" => Shape::Switch,
        "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize" => Shape::Whole(ty),
        "f32" | "f64" => Shape::Real(ty),
        "String" => Shape::Text,
        _ => Shape::Other,
      }
    }
    _ => Shape::Other,
  }
}

#[cfg(test)]
mod tests {
  use syn::{DeriveInput, parse_quote};

  use super::expand;

  fn refuse(input: &DeriveInput) -> String {
    expand(input).expect_err("refused").to_string()
  }

  #[test]
  fn refuses_a_field_with_no_help_or_a_type_no_kind_reads() {
    assert_eq!(
      refuse(&parse_quote! {
        struct Arguments {
          ticks: u32,
        }
      }),
      "an argument's doc comment is its help: `/// ..`"
    );
    assert!(
      refuse(&parse_quote! {
        struct Arguments {
          /// The rules.
          rules: Rules,
        }
      })
      .starts_with("an argument is a `bool`"),
      "a unit enum is marked a choice"
    );
  }

  #[test]
  fn refuses_keys_beside_a_kind_they_do_not_bound() {
    assert_eq!(
      refuse(&parse_quote! {
        struct Arguments {
          /// The name.
          #[argument(min = 0, max = 1)]
          name: String,
        }
      }),
      "`min`, `max`, `above` and `below` bound a number or a point"
    );
    assert_eq!(
      refuse(&parse_quote! {
        struct Arguments {
          /// The factor.
          #[argument(min = 0.0, above = 0.0)]
          factor: f32,
        }
      }),
      "`min` and `above`, or `max` and `below`, bound one end: one of them"
    );
    assert_eq!(
      refuse(&parse_quote! {
        struct Arguments {
          /// Whether to cut.
          #[argument(keyword)]
          cut: Option<bool>,
        }
      }),
      "a keyword is a plain `bool`, false when left out"
    );
    assert_eq!(
      refuse(&parse_quote! {
        struct Arguments {
          /// The line.
          #[argument(rest)]
          line: String,
          /// The count.
          count: u32,
        }
      }),
      "`rest` is the last argument, never repeated: it takes the rest of the line"
    );
  }

  #[test]
  fn refuses_a_serde_rename() {
    assert_eq!(
      refuse(&parse_quote! {
        #[serde(rename_all = "camelCase")]
        struct Arguments {
          /// The count.
          count: u32,
        }
      }),
      "an argument is named as its field is written: no serde `rename` or `rename_all`"
    );
  }
}
