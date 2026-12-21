use crate::graph::resource::GraphTextureDescriptor;

/// What makes two transient textures interchangeable: everything but the label, and the usage the graph gathered. A
/// colour attachment may always be sampled, whether or not this frame samples it, so a reader coming or going, as a
/// distortion's does, leaves it the texture it was rather than asking for another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TransientTextureKey {
  pub size: wgpu::Extent3d,
  pub mip_level_count: u32,
  pub sample_count: u32,
  pub dimension: wgpu::TextureDimension,
  pub format: wgpu::TextureFormat,
  pub view_dimension: wgpu::TextureViewDimension,
  pub usage: wgpu::TextureUsages,
}

impl TransientTextureKey {
  pub fn new(descriptor: &GraphTextureDescriptor, mut usage: wgpu::TextureUsages) -> Self {
    if usage.contains(wgpu::TextureUsages::RENDER_ATTACHMENT) && !descriptor.format.is_depth_stencil_format() {
      usage |= wgpu::TextureUsages::TEXTURE_BINDING;
    }

    Self {
      size: descriptor.size,
      mip_level_count: descriptor.mip_level_count,
      sample_count: descriptor.sample_count,
      dimension: descriptor.dimension,
      format: descriptor.format,
      view_dimension: descriptor.view_dimension,
      usage,
    }
  }
}
