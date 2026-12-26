use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{Data, DataEnum, DeriveInput, Error};

use crate::text_variant::TextVariant;

/// Fieldless enum with the text of each variant, from which the derives are expanded.
pub(crate) struct TextEnum {
  name: Ident,
  variants: Vec<TextVariant>,
}

impl TextEnum {
  /// Reads the enum declared by `input`; `derive` names the derive in errors.
  ///
  /// # Errors
  ///
  /// Returns an error for an input that is not an enum, for a generic enum, and for all variants [`TextVariant::read`]
  /// refuses at once.
  pub(crate) fn read(input: TokenStream, derive: &str) -> syn::Result<Self> {
    let input: DeriveInput = syn::parse2(input)?;
    let Data::Enum(DataEnum { variants, .. }) = &input.data else {
      return Err(Error::new_spanned(
        &input.ident,
        format!("`{derive}` can only be derived for enums"),
      ));
    };

    if !input.generics.params.is_empty() {
      return Err(Error::new_spanned(
        &input.generics,
        format!("`{derive}` does not support generic enums"),
      ));
    }

    let mut read: Vec<TextVariant> = Vec::with_capacity(variants.len());
    let mut errors: Option<Error> = None;

    for variant in variants {
      match TextVariant::read(variant) {
        Ok(variant) => read.push(variant),
        Err(error) => match &mut errors {
          Some(errors) => errors.combine(error),
          None => errors = Some(error),
        },
      }
    }

    match errors {
      Some(errors) => Err(errors),
      None => Ok(Self {
        name: input.ident,
        variants: read,
      }),
    }
  }

  /// Generates `Display`, writing each variant's text.
  pub(crate) fn expand_display(&self) -> TokenStream {
    let enum_name: &Ident = &self.name;
    let (names, texts) = self.split_variants();

    quote! {
        impl ::core::fmt::Display for #enum_name {
            fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                formatter.write_str(match self {
                    #(Self::#names => #texts,)*
                })
            }
        }
    }
  }

  /// Generates `FromStr`, reading each variant's text in any ASCII case.
  ///
  /// # Errors
  ///
  /// Returns an error when the texts of two variants differ only in case, since the second could never be read.
  pub(crate) fn expand_from_str(&self) -> syn::Result<TokenStream> {
    self.ensure_distinct()?;

    let enum_name: &Ident = &self.name;
    let (names, texts) = self.split_variants();
    let unknown: String = format!("Invalid `{enum_name}` string representation: '{{}}'");

    Ok(quote! {
        impl ::core::str::FromStr for #enum_name {
            type Err = ::xrf_error::XrfError;

            fn from_str(text: &str) -> ::core::result::Result<Self, Self::Err> {
                #(if text.eq_ignore_ascii_case(#texts) {
                    return ::core::result::Result::Ok(Self::#names);
                })*

                ::core::result::Result::Err(::xrf_error::XrfError::invalid(::std::format!(#unknown, text)))
            }
        }
    })
  }

  /// Generates `VARIANTS`, every variant in declaration order.
  pub(crate) fn expand_variants(&self) -> TokenStream {
    let enum_name: &Ident = &self.name;
    let (names, _) = self.split_variants();

    quote! {
        impl #enum_name {
            /// Every variant, in declaration order.
            pub const VARIANTS: &'static [Self] = &[#(Self::#names),*];
        }
    }
  }

  fn ensure_distinct(&self) -> syn::Result<()> {
    for (index, variant) in self.variants.iter().enumerate() {
      if let Some(first) = self.variants[..index]
        .iter()
        .find(|first| first.text.eq_ignore_ascii_case(&variant.text))
      {
        return Err(Error::new_spanned(
          &variant.name,
          format!("reads the same text as `{}`, letter case aside", first.name),
        ));
      }
    }

    Ok(())
  }

  /// Returns the variants' names and texts as two lists for `quote!` to repeat together.
  fn split_variants(&self) -> (Vec<&Ident>, Vec<&str>) {
    self
      .variants
      .iter()
      .map(|variant| (&variant.name, variant.text.as_str()))
      .unzip()
  }
}
