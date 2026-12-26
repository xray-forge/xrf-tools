use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Fields};

use crate::archived_field::ArchivedField;

/// Named fields of a struct or of an enum's variant, archived as a struct.
pub(crate) struct ArchivedFields {
  fields: Vec<ArchivedField>,
}

impl ArchivedFields {
  /// Reads `fields`, which must be named, and collects the errors of all of them.
  pub(crate) fn read(fields: &Fields) -> syn::Result<Self> {
    let Fields::Named(named) = fields else {
      return Err(Error::new_spanned(fields, "only named fields are archived"));
    };
    let mut read: Vec<ArchivedField> = Vec::with_capacity(named.named.len());
    let mut errors: Option<Error> = None;

    for field in &named.named {
      match ArchivedField::read(field) {
        Ok(field) => read.push(field),
        Err(error) => match &mut errors {
          Some(errors) => errors.combine(error),
          None => errors = Some(error),
        },
      }
    }

    match errors {
      Some(errors) => Err(errors),
      None => Ok(Self { fields: read }),
    }
  }

  /// Expands the pattern that binds every field by name.
  ///
  /// It never uses `..`, so a new field is saved unless an attribute says otherwise.
  pub(crate) fn expand_bindings(&self) -> TokenStream {
    let bindings = self.fields.iter().map(ArchivedField::expand_binding);

    quote! { { #(#bindings),* } }
  }

  /// Expands the writing of the bound fields as a struct into `writer`.
  pub(crate) fn expand_write(&self) -> TokenStream {
    let writes = self.fields.iter().map(ArchivedField::expand_write);

    quote! {
        writer.begin_struct();
        #(#writes)*
        writer.end_struct();
    }
  }

  /// Expands an expression that reads the fields from `reader` into `constructor { .. }`, for the type `owner`.
  pub(crate) fn expand_read(&self, owner: &str, constructor: &TokenStream) -> TokenStream {
    let slots = self.fields.iter().filter_map(ArchivedField::expand_slot);
    let arms = self.fields.iter().filter_map(|field| field.expand_arm(owner));
    let values = self.fields.iter().map(|field| field.expand_value(owner));

    quote! {
        {
            #(#slots)*

            reader.begin_struct()?;

            while let ::core::option::Option::Some(field) = reader.read_field()? {
                match field {
                    #(#arms)*
                    other => reader.skip_field(#owner, other)?,
                }
            }

            reader.end_struct()?;

            #constructor { #(#values),* }
        }
    }
  }
}
