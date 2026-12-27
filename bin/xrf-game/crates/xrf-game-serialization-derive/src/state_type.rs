use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{Data, DataEnum, DataStruct, DeriveInput, Error, Generics, LitStr, Path, parse_quote};

use crate::state_fields::StateFields;
use crate::state_shape::StateShape;
use crate::state_variant::StateVariant;

/// Struct or enum that derives `StateSerialize`.
pub(crate) struct StateType {
  ident: Ident,
  /// Type's name in errors and notes, without `r#`.
  name: String,
  generics: Generics,
  shape: StateShape,
  /// Method of `#[state(rebuild = "method")]`, called after reading to rebuild derived fields.
  rebuild: Option<Path>,
}

impl StateType {
  /// Returns the path of `xrf-game-serialization` in generated code.
  pub(crate) fn get_crate_path() -> TokenStream {
    quote!(::xrf_game_serialization)
  }

  /// Reads the type declared by `input`.
  ///
  /// # Errors
  ///
  /// Returns the errors found, for a union, unnamed fields, a missing or repeated tag, or an unknown attribute.
  pub(crate) fn read(input: TokenStream) -> syn::Result<Self> {
    let input: DeriveInput = syn::parse2(input)?;
    let mut rebuild: Option<Path> = None;

    for attribute in input
      .attrs
      .iter()
      .filter(|attribute| attribute.path().is_ident("state"))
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

    let shape: StateShape = match &input.data {
      Data::Struct(DataStruct { fields, .. }) => StateShape::Struct(StateFields::read(fields)?),
      Data::Enum(DataEnum { variants, .. }) => {
        if rebuild.is_some() {
          return Err(Error::new_spanned(&input.ident, "only a struct rebuilds after reading"));
        }

        StateShape::Enum(Self::read_variants(variants.iter())?)
      }
      Data::Union(_) => return Err(Error::new_spanned(&input.ident, "a union is not serialized")),
    };

    Ok(Self {
      name: input.ident.unraw().to_string(),
      ident: input.ident,
      generics: input.generics,
      shape,
      rebuild,
    })
  }

  /// Expands the `StateSerialize` implementation, which requires `StateSerialize` of every type parameter.
  pub(crate) fn expand(&self) -> TokenStream {
    let ident: &Ident = &self.ident;
    let serialization: TokenStream = Self::get_crate_path();
    let mut generics: Generics = self.generics.clone();
    let parameters: Vec<Ident> = generics
      .type_params()
      .map(|parameter| parameter.ident.clone())
      .collect();

    for parameter in &parameters {
      generics
        .make_where_clause()
        .predicates
        .push(parse_quote! { #parameter: #serialization::StateSerialize });
    }

    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let write: TokenStream = self.expand_write();
    let read: TokenStream = self.expand_read();
    quote! {
        impl #impl_generics #serialization::StateSerialize for #ident #type_generics #where_clause {
            fn write<W: #serialization::StateWriter>(&self, writer: &mut W) {
                #write
            }

            fn read(
                reader: &mut #serialization::StateReader<'_>,
            ) -> #serialization::__private::XrfResult<Self> {
                #read
            }
        }
    }
  }

  fn read_variants<'a>(variants: impl Iterator<Item = &'a syn::Variant>) -> syn::Result<Vec<StateVariant>> {
    let mut read: Vec<StateVariant> = Vec::new();
    let mut errors: Option<Error> = None;

    for variant in variants {
      let result: syn::Result<StateVariant> =
        StateVariant::read(variant).and_then(|variant| match read.iter().find(|earlier| earlier.tag == variant.tag) {
          Some(earlier) => Err(Error::new_spanned(
            variant.get_ident(),
            format!("takes tag {} that `{}` has", variant.tag, earlier.get_ident()),
          )),
          None => Ok(variant),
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
      StateShape::Struct(fields) => {
        let bindings: TokenStream = fields.expand_bindings();
        let write: TokenStream = fields.expand_write();

        quote! {
            let Self #bindings = self;

            #write
        }
      }
      StateShape::Enum(variants) => {
        let arms = variants.iter().map(StateVariant::expand_write);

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
      StateShape::Struct(fields) => {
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
      StateShape::Enum(variants) => {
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
