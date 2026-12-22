use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{Error, Expr, Type};

use crate::bound_field::BoundField;
use crate::parameter_binding::{Access, Dimension, ParameterBinding, Sample, SamplerKind, StorageFormat};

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

  /// Adds the field bound as `binding`.
  pub(crate) fn add_binding(&mut self, field: &BoundField<'_>, binding: &ParameterBinding) -> syn::Result<()> {
    match binding {
      ParameterBinding::Uniform => self.add_uniform(field),
      ParameterBinding::Storage => self.add_storage(field),
      ParameterBinding::Texture { dimension, sample } => self.add_texture(field, *dimension, *sample)?,
      ParameterBinding::StorageTexture {
        dimension,
        format,
        access,
      } => self.add_storage_texture(field, *dimension, format, *access)?,
      ParameterBinding::Sampler { kind } => self.add_sampler(field, *kind),
      ParameterBinding::AccelerationStructure => self.add_acceleration_structure(field),
    }

    Ok(())
  }

  fn add_uniform(&mut self, field: &BoundField<'_>) {
    let BoundField { ident, ty, index, name } = field;
    let (core, prefix): (TokenStream, TokenStream) = (Self::get_core(), self.get_var_prefix(field));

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
    self.buffer_accesses.push(quote! {
      if let ::core::option::Option::Some(buffer) = #core::UniformField::get_graph_buffer(&self.#ident) {
        accesses.push((buffer, #core::GraphBufferAccess::Uniform));
      }
    });
    self
      .resources
      .push(quote!(bindings.push(#core::UniformField::get_binding(&self.#ident, resources));));
    self
      .dynamic_offsets
      .push(quote!(offsets.push(#core::UniformField::get_dynamic_offset(&self.#ident));));
  }

  fn add_storage(&mut self, field: &BoundField<'_>) {
    let BoundField { ident, ty, index, name } = field;
    let (core, prefix): (TokenStream, TokenStream) = (Self::get_core(), self.get_var_prefix(field));
    let owner: &Ident = self.owner;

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

  /// A sampled texture, or a binding array of them where the field is an array.
  fn add_texture(&mut self, field: &BoundField<'_>, dimension: Dimension, sample: Sample) -> syn::Result<()> {
    let BoundField { ident, ty, index, name } = field;
    let (core, prefix): (TokenStream, TokenStream) = (Self::get_core(), self.get_var_prefix(field));

    if matches!((sample, dimension), (Sample::Depth, Dimension::D3)) {
      return Err(Error::new_spanned(ident, "A depth texture is not three-dimensional"));
    }

    let view: TokenStream = dimension.to_view();
    let sample_type: TokenStream = sample.to_type();
    let wgsl_type: String = sample.format_texture(dimension);

    match ty {
      // Every element sampled, bound as one array of views.
      Type::Array(array) => {
        let length: &Expr = &array.len;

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
      _ => {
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

    Ok(())
  }

  fn add_storage_texture(
    &mut self,
    field: &BoundField<'_>,
    dimension: Dimension,
    format: &StorageFormat,
    access: Access,
  ) -> syn::Result<()> {
    let BoundField { ident, index, name, .. } = field;
    let (core, prefix): (TokenStream, TokenStream) = (Self::get_core(), self.get_var_prefix(field));

    if matches!(dimension, Dimension::Cube | Dimension::CubeArray) {
      return Err(Error::new_spanned(
        ident,
        "A storage texture is two- or three-dimensional",
      ));
    }

    let view: TokenStream = dimension.to_view();
    let (wgpu_access, graph_access): (TokenStream, TokenStream) = match access {
      Access::Read => (
        quote!(#core::wgpu::StorageTextureAccess::ReadOnly),
        quote!(#core::GraphTextureAccess::StorageRead),
      ),
      Access::Write => (
        quote!(#core::wgpu::StorageTextureAccess::WriteOnly),
        quote!(#core::GraphTextureAccess::StorageWrite),
      ),
      Access::ReadWrite => (
        quote!(#core::wgpu::StorageTextureAccess::ReadWrite),
        quote!(#core::GraphTextureAccess::StorageReadWrite),
      ),
    };
    let variant: &Ident = &format.variant;
    let wgsl_type: String = format!(
      "texture_storage_{}<{}, {}>",
      dimension.get_wgsl_name(),
      format.wgsl,
      access.get_wgsl_name()
    );
    let is_writable: bool = !matches!(access, Access::Read);

    self.layout_entries.push(quote! {
      entries.push(#core::PassBindingLayout::storage_texture(
        #index, #wgpu_access, #core::wgpu::TextureFormat::#variant, #view, #is_writable
      ));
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

    Ok(())
  }

  fn add_sampler(&mut self, field: &BoundField<'_>, kind: SamplerKind) {
    let BoundField { ident, index, name, .. } = field;
    let (core, prefix): (TokenStream, TokenStream) = (Self::get_core(), self.get_var_prefix(field));
    let (binding_type, wgsl_type): (TokenStream, &str) = match kind {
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

  fn add_acceleration_structure(&mut self, field: &BoundField<'_>) {
    let BoundField { ident, index, name, .. } = field;
    let (core, prefix): (TokenStream, TokenStream) = (Self::get_core(), self.get_var_prefix(field));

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

  /// What a field's WGSL declaration opens with: where it is bound, then `var`.
  fn get_var_prefix(&self, BoundField { index, .. }: &BoundField<'_>) -> TokenStream {
    let group: &TokenStream = &self.group;

    quote!(::std::format!("@group({}) @binding({}) var", #group, #index))
  }

  fn get_core() -> TokenStream {
    quote!(::xrf_renderer_core)
  }
}
