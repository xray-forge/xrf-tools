use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{Data, DataEnum, DataStruct, DeriveInput, Error, Generics, LitStr, Path, parse_quote};

use crate::archived_fields::ArchivedFields;
use crate::archived_shape::ArchivedShape;
use crate::archived_variant::ArchivedVariant;

/// A struct or enum deriving `Archived`, and what the derive generates for it.
pub(crate) struct ArchivedType {
  ident: Ident,
  /// Its name in errors and notes, without `r#`.
  name: String,
  generics: Generics,
  shape: ArchivedShape,
  /// The method `#[archived(rebuild = "method")]` names, called on the value read to rebuild its derived fields.
  rebuild: Option<Path>,
}

impl ArchivedType {
  /// Reads the type `input` declares.
  ///
  /// # Errors
  ///
  /// On a union, unnamed fields, an untagged or twice-tagged variant, and unknown attributes, all at once where they
  /// can be.
  pub(crate) fn read(input: TokenStream) -> syn::Result<Self> {
    let input: DeriveInput = syn::parse2(input)?;
    let mut rebuild: Option<Path> = None;

    for attribute in input
      .attrs
      .iter()
      .filter(|attribute| attribute.path().is_ident("archived"))
    {
      attribute.parse_nested_meta(|meta| {
        if !meta.path.is_ident("rebuild") {
          return Err(meta.error("expected `rebuild = \"method\"`"));
        }

        let method: LitStr = meta.value()?.parse()?;

        rebuild = Some(method.parse::<Path>()?);

        Ok(())
      })?;
    }

    let shape: ArchivedShape = match &input.data {
      Data::Struct(DataStruct { fields, .. }) => ArchivedShape::Struct(ArchivedFields::read(fields)?),
      Data::Enum(DataEnum { variants, .. }) => {
        if rebuild.is_some() {
          return Err(Error::new_spanned(&input.ident, "only a struct rebuilds after reading"));
        }

        ArchivedShape::Enum(Self::read_variants(variants.iter())?)
      }
      Data::Union(_) => return Err(Error::new_spanned(&input.ident, "a union is not archived")),
    };

    Ok(Self {
      name: input.ident.unraw().to_string(),
      ident: input.ident,
      generics: input.generics,
      shape,
      rebuild,
    })
  }

  /// `Archived`, with every type parameter bound by it, and `StateDigest` through the digest's writing for a type
  /// without generics; a generic container keeps its own digest for its items that are not archived yet.
  pub(crate) fn expand(&self) -> TokenStream {
    let ident: &Ident = &self.ident;
    let mut generics: Generics = self.generics.clone();
    let parameters: Vec<Ident> = generics
      .type_params()
      .map(|parameter| parameter.ident.clone())
      .collect();

    for parameter in &parameters {
      generics
        .make_where_clause()
        .predicates
        .push(parse_quote! { #parameter: ::xrf_game_objects::Archived });
    }

    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let write: TokenStream = self.expand_write();
    let read: TokenStream = self.expand_read();
    let digest: TokenStream = match self.generics.params.is_empty() {
      true => quote! {
          impl ::xrf_game_objects::StateDigest for #ident {
              fn digest(&self, hasher: &mut ::xrf_game_objects::StateHasher) {
                  ::xrf_game_objects::Archived::write(self, &mut ::xrf_game_objects::DigestWriter::new(hasher));
              }
          }
      },
      false => TokenStream::new(),
    };

    quote! {
        impl #impl_generics ::xrf_game_objects::Archived for #ident #type_generics #where_clause {
            fn write<W: ::xrf_game_objects::StateWriter>(&self, writer: &mut W) {
                #write
            }

            fn read(
                reader: &mut ::xrf_game_objects::StateReader<'_>,
            ) -> ::xrf_game_objects::__private::XrfResult<Self> {
                #read
            }
        }

        #digest
    }
  }

  fn read_variants<'a>(variants: impl Iterator<Item = &'a syn::Variant>) -> syn::Result<Vec<ArchivedVariant>> {
    let mut read: Vec<ArchivedVariant> = Vec::new();
    let mut errors: Option<Error> = None;

    for variant in variants {
      let result: syn::Result<ArchivedVariant> = ArchivedVariant::read(variant).and_then(|variant| {
        match read.iter().find(|earlier| earlier.tag == variant.tag) {
          Some(earlier) => Err(Error::new_spanned(
            variant.get_ident(),
            format!("takes tag {} that `{}` has", variant.tag, earlier.get_ident()),
          )),
          None => Ok(variant),
        }
      });

      match result {
        Ok(variant) => read.push(variant),
        Err(error) => match &mut errors {
          Some(errors) => errors.combine(error),
          None => errors = Some(error),
        },
      }
    }

    match errors {
      Some(errors) => Err(errors),
      None => Ok(read),
    }
  }

  fn expand_write(&self) -> TokenStream {
    match &self.shape {
      ArchivedShape::Struct(fields) => {
        let bindings: TokenStream = fields.expand_bindings();
        let write: TokenStream = fields.expand_write();

        quote! {
            let Self #bindings = self;

            #write
        }
      }
      ArchivedShape::Enum(variants) => {
        let arms = variants.iter().map(ArchivedVariant::expand_write);

        quote! {
            match self {
                #(#arms)*
            }
        }
      }
    }
  }

  fn expand_read(&self) -> TokenStream {
    let owner: &str = &self.name;

    match &self.shape {
      ArchivedShape::Struct(fields) => {
        let read: TokenStream = fields.expand_read(owner, &quote! { Self });

        match &self.rebuild {
          Some(rebuild) => quote! {
              let mut value: Self = #read;

              Self::#rebuild(&mut value);

              ::core::result::Result::Ok(value)
          },
          None => quote! { ::core::result::Result::Ok(#read) },
        }
      }
      ArchivedShape::Enum(variants) => {
        let arms = variants.iter().map(|variant| variant.expand_read(owner));

        quote! {
            let value: Self = match reader.begin_variant()? {
                #(#arms)*
                other => return ::core::result::Result::Err(reader.refuse_variant(#owner, other)),
            };

            reader.end_variant()?;

            ::core::result::Result::Ok(value)
        }
      }
    }
  }
}
