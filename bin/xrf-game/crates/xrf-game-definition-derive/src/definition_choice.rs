use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{Data, DataEnum, DeriveInput, Error, Fields, LitStr};

use crate::definition_help::read_help;

/// Expands `#[derive(DefinitionChoice)]`: an enum of plain variants, each read from one word.
pub(crate) fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
  let model: TokenStream = quote!(::xrf_game_definition);
  let name: &Ident = &input.ident;
  let refusal: &str = "`DefinitionChoice` can only be derived for an enum of plain variants";

  let Data::Enum(DataEnum { variants, .. }) = &input.data else {
    return Err(Error::new_spanned(name, refusal));
  };
  let mut idents: Vec<&Ident> = Vec::with_capacity(variants.len());
  let mut words: Vec<String> = Vec::with_capacity(variants.len());
  let mut helps: Vec<LitStr> = Vec::with_capacity(variants.len());

  for variant in variants {
    if !matches!(variant.fields, Fields::Unit) {
      return Err(Error::new_spanned(variant, refusal));
    }

    idents.push(&variant.ident);
    words.push(format_snake_case(&variant.ident.to_string()));
    helps.push(read_help(&variant.attrs, variant)?);
  }

  Ok(quote! {
    impl #model::DefinitionValue for #name {
      fn describe() -> #model::DefinitionValueType {
        #model::DefinitionValueType::Choice(&[
          #(#model::DefinitionChoiceValue { name: #words, help: #helps }),*
        ])
      }

      fn parse(text: &str) -> ::std::result::Result<Self, ::std::string::String> {
        match text {
          #(#words => ::std::result::Result::Ok(Self::#idents),)*
          _ => ::std::result::Result::Err(
            <Self as #model::DefinitionValue>::describe().describe_mismatch(text),
          ),
        }
      }
    }

    impl #model::DefinitionChoice for #name {
      fn get_name(&self) -> &'static str {
        match self {
          #(Self::#idents => #words),*
        }
      }
    }
  })
}

/// Returns the name of a variant or a type in snake case: `has_duration` for `HasDuration`.
pub(crate) fn format_snake_case(name: &str) -> String {
  let mut word: String = String::with_capacity(name.len());

  for character in name.chars() {
    if character.is_uppercase() && !word.is_empty() {
      word.push('_');
    }

    word.extend(character.to_lowercase());
  }

  word
}

#[cfg(test)]
mod tests {
  use syn::parse_quote;

  use super::{expand, format_snake_case};

  #[test]
  fn names_a_variant_as_files_write_names() {
    assert_eq!(format_snake_case("Automatic"), "automatic");
    assert_eq!(format_snake_case("HasDuration"), "has_duration");
  }

  #[test]
  fn refuses_a_variant_holding_a_value() {
    assert_eq!(
      expand(&parse_quote! {
        enum Duration {
          /// Lasts this long.
          Timed(f32),
        }
      })
      .expect_err("refused")
      .to_string(),
      "`DefinitionChoice` can only be derived for an enum of plain variants"
    );
  }
}
