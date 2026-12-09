use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{Attribute, Data, DataStruct, DeriveInput, Error, Fields, GenericParam, LitInt};

use crate::binding_numbering::BindingNumbering;
use crate::bound_field::BoundField;
use crate::parameter_binding::{ParameterBinding, read_index};
use crate::parameter_expansion::ParameterExpansion;
use crate::parameter_field::ParameterField;

/// Expands `#[derive(PassParameters)]`: one bind group's layout, WGSL declarations, graph accesses and bindings, a
/// binding per field or a run per included struct, numbered as [`BindingNumbering`] numbers them.
pub(crate) fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
  let name: &Ident = &input.ident;
  let fields = match &input.data {
    Data::Struct(DataStruct {
      fields: Fields::Named(fields),
      ..
    }) => &fields.named,
    _ => {
      return Err(Error::new_spanned(
        name,
        "`PassParameters` can only be derived for a struct with named fields",
      ));
    }
  };

  // The layout is cached by the struct's name alone, so a type or const parameter would share one layout between
  // instantiations that bind differently; a lifetime changes no layout.
  if let Some(parameter) = input
    .generics
    .params
    .iter()
    .find(|parameter| !matches!(parameter, GenericParam::Lifetime(_)))
  {
    return Err(Error::new_spanned(
      parameter,
      "`PassParameters` cannot be derived for a struct with type or const parameters, which its cached layout ignores",
    ));
  }

  let group: u32 = read_group(&input.attrs, name)?;

  if fields.is_empty() {
    return Err(Error::new_spanned(
      name,
      "A `PassParameters` struct needs at least one binding",
    ));
  }

  let mut numbering: BindingNumbering = BindingNumbering::new();
  let mut expansion: ParameterExpansion<'_> = ParameterExpansion::new(name, quote!(#group));

  for field in fields {
    let ident: &Ident = field.ident.as_ref().expect("named fields");
    let field_name: String = ident.to_string();

    match ParameterField::read(&field.attrs, ident)? {
      ParameterField::Included => {
        if read_index(&field.attrs)?.is_some() {
          return Err(Error::new_spanned(
            ident,
            "an included struct takes its bindings after every one before it, so it is not numbered",
          ));
        }

        let first: TokenStream = numbering.take_included(&field.ty);

        expansion.add_included(ident, &field.ty, &first, &quote!(#field_name));
      }
      ParameterField::Binding(binding) => {
        let given: Option<u32> = read_index(&field.attrs)?;
        let bound: BoundField<'_> = BoundField {
          ident,
          ty: &field.ty,
          index: match &binding {
            ParameterBinding::Uniform => numbering.take_uniform(given, ident)?,
            _ => numbering.take(given, ident)?,
          },
          name: quote!(#field_name),
        };

        expansion.add_binding(&bound, &binding)?;
      }
    }
  }

  let core: TokenStream = quote!(::xrf_renderer_core);
  let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
  let key: String = name.to_string();
  let ParameterExpansion {
    layout_entries,
    wgsl,
    declares,
    texture_accesses,
    buffer_accesses,
    resources,
    dynamic_offsets,
    stride_checks,
    ..
  } = expansion;

  Ok(quote! {
    #(#stride_checks)*

    impl #impl_generics #core::PassParameters for #name #type_generics #where_clause {
      const GROUP: u32 = #group;
      const LAYOUT_KEY: &'static str = ::core::concat!(::core::module_path!(), "::", #key);

      fn get_layout_entries() -> ::std::vec::Vec<#core::wgpu::BindGroupLayoutEntry> {
        let mut list: ::std::vec::Vec<#core::wgpu::BindGroupLayoutEntry> = ::std::vec::Vec::new();
        let entries: &mut ::std::vec::Vec<#core::wgpu::BindGroupLayoutEntry> = &mut list;

        #(#layout_entries)*
        list
      }

      fn list_wgsl_bindings() -> ::std::vec::Vec<::std::string::String> {
        let mut list: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::new();
        let lines: &mut ::std::vec::Vec<::std::string::String> = &mut list;

        #(#wgsl)*
        list
      }

      fn declare(declarations: &mut #core::ShaderDeclarations) {
        #(#declares)*
      }

      fn list_texture_accesses(&self) -> ::std::vec::Vec<(#core::GraphTexture, #core::GraphTextureAccess)> {
        let mut list: ::std::vec::Vec<(#core::GraphTexture, #core::GraphTextureAccess)> = ::std::vec::Vec::new();
        let accesses: &mut ::std::vec::Vec<(#core::GraphTexture, #core::GraphTextureAccess)> = &mut list;

        #(#texture_accesses)*
        list
      }

      fn list_buffer_accesses(&self) -> ::std::vec::Vec<(#core::GraphBuffer, #core::GraphBufferAccess)> {
        let mut list: ::std::vec::Vec<(#core::GraphBuffer, #core::GraphBufferAccess)> = ::std::vec::Vec::new();
        let accesses: &mut ::std::vec::Vec<(#core::GraphBuffer, #core::GraphBufferAccess)> = &mut list;

        #(#buffer_accesses)*
        list
      }

      fn list_bindings<'r>(&'r self, resources: &dyn #core::PassResources<'r>) -> ::std::vec::Vec<#core::PassBinding<'r>> {
        let mut list: ::std::vec::Vec<#core::PassBinding<'r>> = ::std::vec::Vec::new();
        let bindings: &mut ::std::vec::Vec<#core::PassBinding<'r>> = &mut list;
        let _ = resources;

        #(#resources)*
        list
      }

      fn list_dynamic_offsets(&self) -> ::std::vec::Vec<u32> {
        let mut list: ::std::vec::Vec<u32> = ::std::vec::Vec::new();
        let offsets: &mut ::std::vec::Vec<u32> = &mut list;

        #(#dynamic_offsets)*
        list
      }
    }
  })
}

fn read_group(attrs: &[Attribute], name: &Ident) -> syn::Result<u32> {
  let mut group: Option<u32> = None;

  for attr in attrs.iter().filter(|attr| attr.path().is_ident("parameters")) {
    attr.parse_nested_meta(|meta| {
      if meta.path.is_ident("group") {
        if group.is_some() {
          return Err(meta.error("the group is given once"));
        }

        group = Some(meta.value()?.parse::<LitInt>()?.base10_parse()?);
        Ok(())
      } else {
        Err(meta.error("expected `group = <index>`"))
      }
    })?;
  }

  group.ok_or_else(|| Error::new_spanned(name, "`PassParameters` needs `#[parameters(group = <index>)]`"))
}
