use crate::shader::ShaderType;

/// Layout entries for each kind of binding that `#[derive(PassParameters)]` accepts.
///
/// A binding is visible to every stage, except that WebGPU keeps writable ones out of vertex shaders.
pub struct PassBindingLayout;

impl PassBindingLayout {
  const EVERY_STAGE: wgpu::ShaderStages = wgpu::ShaderStages::VERTEX_FRAGMENT.union(wgpu::ShaderStages::COMPUTE);
  const WRITABLE_STAGES: wgpu::ShaderStages = wgpu::ShaderStages::FRAGMENT.union(wgpu::ShaderStages::COMPUTE);

  /// Returns a uniform read at a dynamic offset.
  pub fn uniform<T: ShaderType>(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
      binding,
      visibility: Self::EVERY_STAGE,
      ty: wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: true,
        min_binding_size: wgpu::BufferSize::new(T::SIZE),
      },
      count: None,
    }
  }

  /// Returns a storage buffer; a writable one is visible only to the fragment and compute stages.
  pub fn storage(binding: u32, is_writable: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
      binding,
      visibility: Self::get_visibility(is_writable),
      ty: wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage {
          read_only: !is_writable,
        },
        has_dynamic_offset: false,
        min_binding_size: None,
      },
      count: None,
    }
  }

  /// Returns a sampled texture.
  pub fn texture(
    binding: u32,
    sample_type: wgpu::TextureSampleType,
    view_dimension: wgpu::TextureViewDimension,
  ) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
      binding,
      visibility: Self::EVERY_STAGE,
      ty: wgpu::BindingType::Texture {
        sample_type,
        view_dimension,
        multisampled: false,
      },
      count: None,
    }
  }

  /// Returns a binding array of `count` sampled textures of one type.
  pub fn texture_array(
    binding: u32,
    sample_type: wgpu::TextureSampleType,
    view_dimension: wgpu::TextureViewDimension,
    count: u32,
  ) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
      count: std::num::NonZeroU32::new(count),
      ..Self::texture(binding, sample_type, view_dimension)
    }
  }

  /// Returns a storage texture; a writable one is visible only to the fragment and compute stages.
  pub fn storage_texture(
    binding: u32,
    access: wgpu::StorageTextureAccess,
    format: wgpu::TextureFormat,
    view_dimension: wgpu::TextureViewDimension,
    is_writable: bool,
  ) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
      binding,
      visibility: Self::get_visibility(is_writable),
      ty: wgpu::BindingType::StorageTexture {
        access,
        format,
        view_dimension,
      },
      count: None,
    }
  }

  /// Returns a sampler.
  pub fn sampler(binding: u32, ty: wgpu::SamplerBindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
      binding,
      visibility: Self::EVERY_STAGE,
      ty: wgpu::BindingType::Sampler(ty),
      count: None,
    }
  }

  /// Returns a top-level acceleration structure, visible only to the fragment and compute stages.
  pub fn acceleration_structure(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
      binding,
      visibility: Self::WRITABLE_STAGES,
      ty: wgpu::BindingType::AccelerationStructure { vertex_return: false },
      count: None,
    }
  }

  fn get_visibility(is_writable: bool) -> wgpu::ShaderStages {
    if is_writable {
      Self::WRITABLE_STAGES
    } else {
      Self::EVERY_STAGE
    }
  }
}
