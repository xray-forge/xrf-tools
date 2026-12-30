use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::{Data, DataStruct, DeriveInput, Error, Fields, LitStr, Type};

use crate::definition_choice::format_snake_case;
use crate::definition_field::describe_field;
use crate::definition_help::read_help;

/// Expands `#[derive(Definition)]`: a struct's schema and its reading, and its kind when `#[definition(kind = ..)]`
/// names one.
pub(crate) fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
  let model: TokenStream = quote!(::xrf_game_definition);
  let name: &Ident = &input.ident;

  if !input.generics.params.is_empty() {
    return Err(Error::new_spanned(
      &input.generics,
      "`Definition` cannot be derived for a generic type",
    ));
  }

  let Data::Struct(DataStruct {
    fields: Fields::Named(fields),
    ..
  }) = &input.data
  else {
    return Err(Error::new_spanned(
      name,
      "`Definition` can only be derived for a struct with named fields",
    ));
  };
  let help: LitStr = read_help(&input.attrs, name)?;
  let type_name: String = format_snake_case(&name.to_string());
  let schemas: Vec<TokenStream> = fields.named.iter().map(describe_field).collect::<syn::Result<_>>()?;
  let idents: Vec<&Ident> = fields.named.iter().filter_map(|field| field.ident.as_ref()).collect();
  let types: Vec<&Type> = fields.named.iter().map(|field| &field.ty).collect();
  let indexes: Vec<usize> = (0..idents.len()).collect();
  let values: Vec<Ident> = indexes.iter().map(|index| format_ident!("value_{index}")).collect();
  let kind: Option<TokenStream> = read_kind(input)?.map(|kind| {
    quote! {
      impl #model::DefinitionType for #name {
        type Kind = #kind;
      }
    }
  });

  Ok(quote! {
    impl #model::DefinitionPart for #name {
      fn describe() -> &'static #model::DefinitionSchema {
        static SCHEMA: ::std::sync::LazyLock<#model::DefinitionSchema> =
          ::std::sync::LazyLock::new(|| #model::DefinitionSchema {
            name: #type_name,
            help: #help,
            fields: ::std::vec![#(#schemas),*],
            variants: ::std::option::Option::None,
          });

        &SCHEMA
      }

      fn read(reader: &mut #model::DefinitionReader<'_>) -> ::std::option::Option<Self> {
        // Every field is read before a missing one ends the struct, so each issue is reported.
        #(
          let #values: ::std::option::Option<#types> =
            reader.read(&<Self as #model::DefinitionPart>::describe().fields[#indexes]);
        )*

        ::std::option::Option::Some(Self { #(#idents: #values?),* })
      }
    }

    impl #model::DefinitionItem for #name {
      fn describe_item() -> #model::DefinitionShape {
        #model::DefinitionShape::Part(<Self as #model::DefinitionPart>::describe)
      }

      fn describe_list() -> #model::DefinitionShape {
        #model::DefinitionShape::Records(<Self as #model::DefinitionPart>::describe)
      }

      fn read_item(
        reader: &mut #model::DefinitionReader<'_>,
        field: &#model::DefinitionFieldSchema,
      ) -> ::std::option::Option<Self> {
        reader.read_part(field)
      }

      fn read_list(
        reader: &mut #model::DefinitionReader<'_>,
        field: &#model::DefinitionFieldSchema,
      ) -> ::std::option::Option<::std::vec::Vec<Self>> {
        reader.read_parts(field)
      }
    }

    #kind
  })
}

/// Returns the kind of `#[definition(kind = ..)]`, or `None` for a part.
fn read_kind(input: &DeriveInput) -> syn::Result<Option<Type>> {
  let mut kind: Option<Type> = None;

  for attr in input.attrs.iter().filter(|attr| attr.path().is_ident("definition")) {
    attr.parse_nested_meta(|meta| {
      if !meta.path.is_ident("kind") {
        return Err(meta.error("expected `kind = ..`"));
      }

      kind = Some(meta.value()?.parse()?);

      Ok(())
    })?;
  }

  Ok(kind)
}

#[cfg(test)]
mod tests {
  use syn::{DeriveInput, parse_quote};

  use super::expand;

  fn refuse(input: &DeriveInput) -> String {
    expand(input).expect_err("refused").to_string()
  }

  #[test]
  fn refuses_what_has_no_help_or_no_named_fields() {
    let help: &str = "its doc comment is its help: `/// ..`";

    assert_eq!(
      refuse(&parse_quote! {
        struct Fire {
          /// The rate.
          rate: f32,
        }
      }),
      help
    );
    assert_eq!(
      refuse(&parse_quote! {
        /// How it fires.
        struct Fire {
          rate: f32,
        }
      }),
      help
    );
    assert_eq!(
      refuse(&parse_quote! {
        /// How it fires.
        struct Fire(f32);
      }),
      "`Definition` can only be derived for a struct with named fields"
    );
  }

  #[test]
  fn refuses_a_default_of_what_may_be_left_out_and_two_bounds_of_one_end() {
    assert!(
      refuse(&parse_quote! {
        /// How it fires.
        struct Fire {
          /// The rate.
          #[field(default = 1.0)]
          rate: Option<f32>,
        }
      })
      .starts_with("`default` is a plain value's")
    );
    assert!(
      refuse(&parse_quote! {
        /// How it fires.
        struct Fire {
          /// The rate.
          #[field(min = 0, above = 0)]
          rate: f32,
        }
      })
      .starts_with("`min` and `above`")
    );
    assert_eq!(
      refuse(&parse_quote! {
        /// How it fires.
        struct Fire {
          /// The rate.
          #[field(min = "low")]
          rate: f32,
        }
      }),
      "a bound is a number"
    );
  }
}
