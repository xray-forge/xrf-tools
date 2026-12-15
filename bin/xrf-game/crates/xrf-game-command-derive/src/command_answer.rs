use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{Data, DataStruct, DeriveInput, Error, Field, Fields, LitStr, Type};

use crate::command_arguments::{Shape, find_wrapped, read_help, read_shape, refuse_serde_rename};

/// Expands `#[derive(CommandAnswer)]`: a struct with named fields describes each, in order, as one field of the
/// answer.
pub(crate) fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
  let name: &Ident = &input.ident;

  if !input.generics.params.is_empty() {
    return Err(Error::new_spanned(
      &input.generics,
      "`CommandAnswer` cannot be derived for a generic type",
    ));
  }

  let Data::Struct(DataStruct {
    fields: Fields::Named(fields),
    ..
  }) = &input.data
  else {
    return Err(Error::new_spanned(
      name,
      "`CommandAnswer` can only be derived for a struct with named fields",
    ));
  };

  refuse_serde_rename(&input.attrs, "an answer's field")?;

  let described: Vec<TokenStream> = fields.named.iter().map(describe_field).collect::<syn::Result<_>>()?;

  Ok(quote! {
    impl ::xrf_game_command::CommandAnswer for #name {
      fn describe() -> ::std::vec::Vec<::xrf_game_command::CommandAnswerField> {
        ::std::vec![#(#described),*]
      }
    }
  })
}

/// The answer's field one field describes: its name as written, its doc as its description, its kind, and whether it
/// may be null, as an `Option` is.
fn describe_field(field: &Field) -> syn::Result<TokenStream> {
  let model: TokenStream = quote!(::xrf_game_command);
  let ident: &Ident = field.ident.as_ref().expect("named fields");
  let name: String = ident.unraw().to_string();
  let help: LitStr = read_help(field, "an answer's field")?;

  refuse_serde_rename(&field.attrs, "an answer's field")?;

  let (is_optional, inner): (bool, &Type) = match find_wrapped(&field.ty, "Option") {
    Some(inner) => (true, inner),
    None => (false, &field.ty),
  };
  let kind: TokenStream = match read_shape(inner) {
    Shape::Switch => quote!(#model::CommandAnswerKind::Switch),
    Shape::Whole(ty) => {
      let is_signed: bool = matches!(ty, Type::Path(path) if path.path.segments.last().is_some_and(|segment| {
        segment.ident.to_string().starts_with('i')
      }));

      quote!(#model::CommandAnswerKind::Whole { is_signed: #is_signed })
    }
    Shape::Real(_) => quote!(#model::CommandAnswerKind::Real),
    Shape::Text => quote!(#model::CommandAnswerKind::Text),
    Shape::Point(_) => quote!(#model::CommandAnswerKind::Point),
    Shape::Other => {
      return Err(Error::new_spanned(
        field,
        "an answer's field is a `bool`, a whole or real number, a `String` or an `[f32; 3]` point, each optionally \
         in an `Option`",
      ));
    }
  };

  Ok(quote! {
    #model::CommandAnswerField {
      name: #name,
      help: #help,
      kind: #kind,
      is_optional: #is_optional,
    }
  })
}

#[cfg(test)]
mod tests {
  use syn::{DeriveInput, parse_quote};

  use super::expand;

  /// The message `input`'s expansion refuses it with.
  fn refuse(input: &DeriveInput) -> String {
    expand(input).expect_err("refused").to_string()
  }

  #[test]
  fn refuses_a_field_with_no_description_a_type_no_json_type_reads_or_a_serde_rename() {
    assert_eq!(
      refuse(&parse_quote! {
        struct Answer {
          tick: u64,
        }
      }),
      "an answer's field's doc comment is its help: `/// ..`"
    );
    assert!(
      refuse(&parse_quote! {
        struct Answer {
          /// The ticks.
          ticks: Vec<u64>,
        }
      })
      .starts_with("an answer's field is a `bool`"),
      "a list is no field of an answer"
    );
    assert_eq!(
      refuse(&parse_quote! {
        #[serde(rename_all = "camelCase")]
        struct Answer {
          /// The tick.
          tick: u64,
        }
      }),
      "an answer's field is named as its field is written: no serde `rename` or `rename_all`"
    );
  }
}
