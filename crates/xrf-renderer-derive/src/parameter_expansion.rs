use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{Error, Type};

use crate::parameter_binding::{
  Access, Dimension, ParameterBinding, Sample, SamplerKind, get_array_length, texture_view,
};

/// The code a parameters struct's fields add to its trait's methods: a statement each, every one adding to the list its
/// method builds through a `&mut Vec` of the same name (`entries`, `lines`, `accesses`, `bindings`, `offsets`) or
/// declaring into `declarations`, and the compile-time checks the struct asserts beside them.
pub(crate) struct ParameterExpansion<'a> {
  /// The struct the fields belong to, and the expression its bindings' group is.
  owner: &'a Ident,
  group: TokenStream,
  pub layout_entries: Vec<TokenStream>,
  pub wgsl: Vec<TokenStream>,
  pub declares: Vec<TokenStream>,
  pub texture_accesses: Vec<TokenStream>,
  pub buffer_accesses: Vec<TokenStream>,
  pub resources: Vec<TokenStream>,
  pub dynamic_offsets: Vec<TokenStream>,
  pub stride_checks: Vec<TokenStream>,
}

impl<'a> ParameterExpansion<'a> {
  /// No code yet for the fields of `owner`, whose bindings are of the group the expression `group` is.
  pub(crate) fn new(owner: &'a Ident, group: TokenStream) -> Self {
    Self {
      owner,
      group,
      layout_entries: Vec::new(),
      wgsl: Vec::new(),
      declares: Vec::new(),
      texture_accesses: Vec::new(),
      buffer_accesses: Vec::new(),
      resources: Vec::new(),
      dynamic_offsets: Vec::new(),
      stride_checks: Vec::new(),
    }
  }

  /// Adds the field `ident`, typed `ty`, bound as `binding` at the expression `index` and named the string expression
  /// `name` in WGSL.
  pub(crate) fn add_binding(
    &mut self,
    ident: &Ident,
    ty: &Type,
    binding: &ParameterBinding,
    index: &TokenStream,
    name: &TokenStream,
  ) -> syn::Result<()> {
    let (owner, group) = (self.owner, &self.group);
    let core: TokenStream = quote!(::xrf_renderer_core);
    let prefix: TokenStream = quote!(::std::format!("@group({}) @binding({}) var", #group, #index));

    match binding {
      ParameterBinding::Uniform => {
        self.layout_entries.push(quote! {
          entries.push(#core::PassBindingLayout::uniform::<<#ty as #core::UniformField>::Value>(#index));
        });
        self.wgsl.push(quote! {
          lines.push(::std::format!("{}<uniform> {}: {};", #prefix, #name,
            <<#ty as #core::UniformField>::Value as #core::ShaderType>::get_wgsl_name()));
        });
        self
          .declares
          .push(quote!(<<#ty as #core::UniformField>::Value as #core::ShaderType>::declare(declarations);));
        self
          .resources
          .push(quote!(bindings.push(#core::UniformField::get_binding(&self.#ident, resources));));
        self
          .dynamic_offsets
          .push(quote!(offsets.push(#core::UniformField::get_dynamic_offset(&self.#ident));));
      }
      ParameterBinding::Storage => {
        self.layout_entries.push(quote! {
          entries.push(#core::PassBindingLayout::storage(#index, <#ty as #core::StorageField>::IS_WRITABLE));
        });
        self.wgsl.push(quote! {
          {
            let element: ::std::string::String =
              <<#ty as #core::StorageField>::Element as #core::ShaderType>::get_wgsl_name();

            lines.push(::std::format!("{}<storage, {}> {}: {};", #prefix,
              if <#ty as #core::StorageField>::IS_WRITABLE { "read_write" } else { "read" }, #name,
              if <#ty as #core::StorageField>::IS_ARRAY { ::std::format!("array<{element}>") } else { element }));
          }
        });
        self
          .declares
          .push(quote!(<<#ty as #core::StorageField>::Element as #core::ShaderType>::declare(declarations);));
        self.buffer_accesses.push(quote! {
          accesses.push((#core::StorageField::get_buffer(&self.#ident), #core::StorageField::get_access(&self.#ident)));
        });

        // WGSL steps through an array at its element's size rounded up to its alignment, Rust at its size: a `vec3`
        // is sixteen bytes apart in one and twelve in the other.
        let stride_message: String = format!(
          "`{owner}.{ident}` is an array whose element stride differs between WGSL and Rust: \
           use an element whose size is a multiple of its alignment"
        );

        self.stride_checks.push(quote! {
          const _: () = {
            type Element = <#ty as #core::StorageField>::Element;

            assert!(
              !<#ty as #core::StorageField>::IS_ARRAY
                || #core::round_up(<Element as #core::ShaderType>::ALIGN, <Element as #core::ShaderType>::SIZE)
                  == ::core::mem::size_of::<Element>() as u64,
              #stride_message
            );
          };
        });
        self
          .resources
          .push(quote!(bindings.push(#core::StorageField::get_binding(&self.#ident, resources));));
      }
      ParameterBinding::Texture { dimension, sample } => {
        let (view, wgsl_type) = texture_view(*dimension, *sample, ident)?;
        let sample_type: TokenStream = match sample {
          Sample::Float => quote!(#core::wgpu::TextureSampleType::Float { filterable: true }),
          Sample::Unfilterable => quote!(#core::wgpu::TextureSampleType::Float { filterable: false }),
          Sample::Uint => quote!(#core::wgpu::TextureSampleType::Uint),
          Sample::Sint => quote!(#core::wgpu::TextureSampleType::Sint),
          Sample::Depth => quote!(#core::wgpu::TextureSampleType::Depth),
        };

        match get_array_length(ty) {
          // A binding array: every element sampled, bound as one array of views.
          Some(length) => {
            self.layout_entries.push(quote! {
              entries.push(#core::PassBindingLayout::texture_array(#index, #sample_type, #view, (#length) as u32));
            });
            self.wgsl.push(quote! {
              lines.push(::std::format!("{} {}: binding_array<{}, {}>;", #prefix, #name, #wgsl_type, #length));
            });
            self.texture_accesses.push(quote! {
              accesses.extend(self.#ident.iter().map(|texture| (*texture, #core::GraphTextureAccess::Sampled)));
            });
            self.resources.push(quote! {
              bindings.push(#core::PassBinding::TextureViewArray(
                self.#ident.iter().map(|texture| resources.get_texture(*texture).view).collect()
              ));
            });
          }
          None => {
            self.layout_entries.push(quote! {
              entries.push(#core::PassBindingLayout::texture(#index, #sample_type, #view));
            });
            self
              .wgsl
              .push(quote!(lines.push(::std::format!("{} {}: {};", #prefix, #name, #wgsl_type));));
            self
              .texture_accesses
              .push(quote!(accesses.push((self.#ident, #core::GraphTextureAccess::Sampled));));
            self.resources.push(quote! {
              bindings.push(#core::PassBinding::TextureView(resources.get_texture(self.#ident).view));
            });
          }
        }
      }
      ParameterBinding::StorageTexture {
        dimension,
        format: (format, wgsl_format),
        access,
      } => {
        let (view, wgsl_dimension) = match dimension {
          Dimension::D2 => (quote!(#core::wgpu::TextureViewDimension::D2), "2d"),
          Dimension::D2Array => (quote!(#core::wgpu::TextureViewDimension::D2Array), "2d_array"),
          Dimension::D3 => (quote!(#core::wgpu::TextureViewDimension::D3), "3d"),
          Dimension::Cube | Dimension::CubeArray => {
            return Err(Error::new_spanned(
              ident,
              "A storage texture is two- or three-dimensional",
            ));
          }
        };
        let (wgpu_access, wgsl_access, graph_access) = match access {
          Access::Read => (
            quote!(#core::wgpu::StorageTextureAccess::ReadOnly),
            "read",
            quote!(#core::GraphTextureAccess::StorageRead),
          ),
          Access::Write => (
            quote!(#core::wgpu::StorageTextureAccess::WriteOnly),
            "write",
            quote!(#core::GraphTextureAccess::StorageWrite),
          ),
          Access::ReadWrite => (
            quote!(#core::wgpu::StorageTextureAccess::ReadWrite),
            "read_write",
            quote!(#core::GraphTextureAccess::StorageReadWrite),
          ),
        };
        let wgsl_type: String = format!("texture_storage_{wgsl_dimension}<{wgsl_format}, {wgsl_access}>");
        let is_writable: bool = !matches!(access, Access::Read);

        self.layout_entries.push(quote! {
          entries.push(#core::PassBindingLayout::storage_texture(#index, #wgpu_access, #format, #view, #is_writable));
        });
        self
          .wgsl
          .push(quote!(lines.push(::std::format!("{} {}: {};", #prefix, #name, #wgsl_type));));
        self
          .texture_accesses
          .push(quote!(accesses.push((self.#ident, #graph_access));));
        self.resources.push(quote! {
          bindings.push(#core::PassBinding::TextureView(resources.get_texture(self.#ident).view));
        });
      }
      ParameterBinding::Sampler { kind } => {
        let (binding_type, wgsl_type) = match kind {
          SamplerKind::Filtering => (quote!(#core::wgpu::SamplerBindingType::Filtering), "sampler"),
          SamplerKind::NonFiltering => (quote!(#core::wgpu::SamplerBindingType::NonFiltering), "sampler"),
          SamplerKind::Comparison => (
            quote!(#core::wgpu::SamplerBindingType::Comparison),
            "sampler_comparison",
          ),
        };

        self
          .layout_entries
          .push(quote!(entries.push(#core::PassBindingLayout::sampler(#index, #binding_type));));
        self
          .wgsl
          .push(quote!(lines.push(::std::format!("{} {}: {};", #prefix, #name, #wgsl_type));));
        self
          .resources
          .push(quote!(bindings.push(#core::PassBinding::Sampler(self.#ident));));
      }
      ParameterBinding::AccelerationStructure => {
        self
          .layout_entries
          .push(quote!(entries.push(#core::PassBindingLayout::acceleration_structure(#index));));
        self.wgsl.push(quote! {
          lines.push(::std::format!("{} {}: acceleration_structure;", #prefix, #name));
        });
        self
          .resources
          .push(quote!(bindings.push(#core::PassBinding::AccelerationStructure(self.#ident));));
      }
    }

    Ok(())
  }

  /// Adds the field `ident`, an included struct typed `ty`, its run of bindings from the expression `first` and named
  /// under the string expression `name` in WGSL.
  pub(crate) fn add_included(&mut self, ident: &Ident, ty: &Type, first: &TokenStream, name: &TokenStream) {
    let group: &TokenStream = &self.group;
    let included: TokenStream = quote!(<#ty as ::xrf_renderer_core::IncludedParameters>);

    self
      .layout_entries
      .push(quote!(#included::add_layout_entries(#first, entries);));
    self
      .wgsl
      .push(quote!(#included::add_wgsl_bindings(#group, #first, &#name, lines);));
    self.declares.push(quote!(#included::declare(declarations);));
    self
      .texture_accesses
      .push(quote!(#included::add_texture_accesses(&self.#ident, accesses);));
    self
      .buffer_accesses
      .push(quote!(#included::add_buffer_accesses(&self.#ident, accesses);));
    self
      .resources
      .push(quote!(#included::add_bindings(&self.#ident, resources, bindings);));
    self
      .dynamic_offsets
      .push(quote!(#included::add_dynamic_offsets(&self.#ident, offsets);));
  }
}
