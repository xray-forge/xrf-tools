use proc_macro2::{Literal, TokenStream};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Error, Lit, Token};

/// A literal given to `#[field(..)]`, a minus before it allowed.
pub(crate) struct DefinitionLiteral {
  is_negative: bool,
  literal: Lit,
}

impl Parse for DefinitionLiteral {
  fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
    Ok(Self {
      is_negative: input.parse::<Option<Token![-]>>()?.is_some(),
      literal: input.parse()?,
    })
  }
}

impl DefinitionLiteral {
  /// Returns the text a definition file writes the value as.
  pub(crate) fn format_text(&self) -> syn::Result<String> {
    match &self.literal {
      Lit::Str(text) if !self.is_negative => Ok(text.value()),
      Lit::Bool(flag) if !self.is_negative => Ok(flag.value.to_string()),
      _ => self
        .read_digits("a default is a number, a flag or a text")
        .map(|digits| if self.is_negative { format!("-{digits}") } else { digits }),
    }
  }

  /// Returns the number as an `f64` expression.
  pub(crate) fn expand_number(&self) -> syn::Result<TokenStream> {
    let refusal: &str = "a bound is a number";
    let number: f64 = self
      .read_digits(refusal)?
      .parse()
      .map_err(|_| Error::new_spanned(&self.literal, refusal))?;
    let number: Literal = Literal::f64_suffixed(number);

    Ok(if self.is_negative {
      quote!(-#number)
    } else {
      quote!(#number)
    })
  }

  /// Returns the number's digits without its sign, or refuses with `refusal` what is no number.
  fn read_digits(&self, refusal: &str) -> syn::Result<String> {
    match &self.literal {
      Lit::Int(number) => Ok(String::from(number.base10_digits())),
      Lit::Float(number) => Ok(String::from(number.base10_digits())),
      literal => Err(Error::new_spanned(literal, refusal)),
    }
  }
}
