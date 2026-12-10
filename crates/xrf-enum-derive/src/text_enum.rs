use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{Data, DataEnum, DeriveInput, Error};

use crate::text_variant::TextVariant;

/// A fieldless enum, each variant with the text it reads and writes as, and what the derives generate for it.
pub(crate) struct TextEnum {
  name: Ident,
  variants: Vec<TextVariant>,
}

impl TextEnum {
  /// Reads the enum `input` declares for the derive named `derive`.
  ///
  /// # Errors
  ///
  /// On an input that is not an enum, a generic enum, and every variant [`TextVariant::read`] refuses, all at once.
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

  /// `Display`, writing each variant's text.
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

  /// `FromStr`, reading each variant's text back in any ASCII case.
  ///
  /// # Errors
  ///
  /// When two variants read one text, since parsing would always answer the first.
  pub(crate) fn expand_from_str(&self) -> syn::Result<TokenStream> {
    self.assert_distinct()?;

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

  /// `VARIANTS`, every variant in declaration order.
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

  fn assert_distinct(&self) -> syn::Result<()> {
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

  /// The variants' names and their texts, as `quote!` repeats the two together.
  fn split_variants(&self) -> (Vec<&Ident>, Vec<&str>) {
    self
      .variants
      .iter()
      .map(|variant| (&variant.name, variant.text.as_str()))
      .unzip()
  }
}
