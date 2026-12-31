use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{Data, DataStruct, DeriveInput, Error, Fields};

use crate::binding::parameter_binding::read_index;
use crate::binding_numbering::BindingNumbering;
use crate::bound_field::BoundField;
use crate::parameter_expansion::ParameterExpansion;
use crate::parameter_field::ParameterField;

/// Expands `#[derive(IncludedParameters)]`: a run of bindings numbered from the first index the including field gives.
///
/// Each binding is named in WGSL as the including field's name and its own joined; nested includes join every name.
pub(crate) fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
  let name: &Ident = &input.ident;
  let fields = match &input.data {
    Data::Struct(DataStruct {
      fields: Fields::Named(fields),
      ..
    }) if !fields.named.is_empty() => &fields.named,
    _ => {
      return Err(Error::new_spanned(
        name,
        "`IncludedParameters` can only be derived for a struct with named fields, one binding at least",
      ));
    }
  };

  let mut numbering: BindingNumbering = BindingNumbering::new_from(quote!(first));
  let mut expansion: ParameterExpansion<'_> = ParameterExpansion::new(name, quote!(group));
  let mut counts: Vec<TokenStream> = Vec::new();

  for field in fields {
    let ident: &Ident = field.ident.as_ref().expect("named fields");
    let member: String = ident.to_string();
    let wgsl_name: TokenStream = quote!(::std::format!("{}_{}", field, #member));

    if read_index(&field.attrs)?.is_some() {
      return Err(Error::new_spanned(
        ident,
        "an included struct's bindings follow one another from its first, so none is numbered",
      ));
    }

    match ParameterField::read(&field.attrs, ident)? {
      ParameterField::Included => {
        let ty = &field.ty;

        expansion.add_included(ident, ty, &numbering.take_included(ty), &wgsl_name);
        counts.push(quote!(<#ty as ::xrf_renderer_core::IncludedParameters>::COUNT));
      }
      ParameterField::Binding(binding) => {
        let bound: BoundField<'_> = BoundField {
          ident,
          ty: &field.ty,
          index: numbering.take(None, ident)?,
          name: wgsl_name,
        };

        expansion.add_binding(&bound, &binding)?;
        counts.push(quote!(1));
      }
    }
  }

  let core: TokenStream = quote!(::xrf_renderer_core);
  let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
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

    impl #impl_generics #core::IncludedParameters for #name #type_generics #where_clause {
      const COUNT: u32 = 0 #(+ #counts)*;

      fn add_layout_entries(first: u32, entries: &mut ::std::vec::Vec<#core::wgpu::BindGroupLayoutEntry>) {
        #(#layout_entries)*
      }

      fn add_wgsl_bindings(group: u32, first: u32, field: &str, lines: &mut ::std::vec::Vec<::std::string::String>) {
        #(#wgsl)*
      }

      fn declare(declarations: &mut #core::ShaderDeclarations) {
        #(#declares)*
      }

      fn add_texture_accesses(&self, accesses: &mut ::std::vec::Vec<(#core::GraphTexture, #core::GraphTextureAccess)>) {
        #(#texture_accesses)*
      }

      fn add_buffer_accesses(&self, accesses: &mut ::std::vec::Vec<(#core::GraphBuffer, #core::GraphBufferAccess)>) {
        #(#buffer_accesses)*
      }

      fn add_bindings<'r>(
        &'r self,
        resources: &dyn #core::PassResources<'r>,
        bindings: &mut ::std::vec::Vec<#core::PassBinding<'r>>,
      ) {
        #(#resources)*
      }

      fn add_dynamic_offsets(&self, offsets: &mut ::std::vec::Vec<u32>) {
        #(#dynamic_offsets)*
      }
    }
  })
}
