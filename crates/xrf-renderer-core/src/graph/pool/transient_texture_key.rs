use crate::graph::resource::GraphTextureDescriptor;

/// What makes two transient textures interchangeable: everything but the label, and the usage the graph gathered. A
/// colour texture no shader writes takes every other usage, which costs it nothing, so a pass coming or going, as a copy
/// for an effect only some views show, leaves a texture the one it was, and one drawn into and one copied into share the
/// pool's.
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
  /// The usages a colour texture fit to be drawn into has for nothing.
  const FREE_USAGES: wgpu::TextureUsages = wgpu::TextureUsages::TEXTURE_BINDING
    .union(wgpu::TextureUsages::COPY_SRC)
    .union(wgpu::TextureUsages::COPY_DST);

  pub fn new(descriptor: &GraphTextureDescriptor, mut usage: wgpu::TextureUsages) -> Self {
    // A depth texture none samples stays compressible, and so does a storage texture none copies into: wgpu makes it a
    // render target too, to clear it, only until it is a copy's destination.
    if !descriptor.format.is_depth_stencil_format() && !usage.contains(wgpu::TextureUsages::STORAGE_BINDING) {
      usage |= Self::FREE_USAGES;

      if Self::is_attachable(descriptor) {
        usage |= wgpu::TextureUsages::RENDER_ATTACHMENT;
      }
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

  /// Whether every device draws into a texture of the descriptor's kind.
  fn is_attachable(descriptor: &GraphTextureDescriptor) -> bool {
    descriptor.dimension == wgpu::TextureDimension::D2
      && descriptor
        .format
        .guaranteed_format_features(wgpu::Features::empty())
        .allowed_usages
        .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
  }
}
