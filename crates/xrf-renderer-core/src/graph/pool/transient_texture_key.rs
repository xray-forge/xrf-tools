use crate::graph::resource::GraphTextureDescriptor;

/// Key of interchangeable transient textures: everything but the label, plus the gathered usage.
///
/// A colour texture no shader writes takes every other usage too, at no cost. A pass that comes or goes therefore does
/// not change the key, and a texture drawn into and one copied into share the pool.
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
  /// Usages that cost a colour texture nothing. They are always in its key, so a pass that starts or stops sampling it
  /// keeps the same pooled texture.
  const FREE_USAGES: wgpu::TextureUsages = wgpu::TextureUsages::TEXTURE_BINDING
    .union(wgpu::TextureUsages::COPY_SRC)
    .union(wgpu::TextureUsages::COPY_DST);

  pub fn new(descriptor: &GraphTextureDescriptor, mut usage: wgpu::TextureUsages) -> Self {
    // An unsampled depth texture stays compressible, and so does a storage texture that is not a copy destination: wgpu
    // makes such a texture a render target, to clear it, only until it is one.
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

  /// Returns whether every device can draw into a texture of this descriptor.
  fn is_attachable(descriptor: &GraphTextureDescriptor) -> bool {
    descriptor.dimension == wgpu::TextureDimension::D2
      && descriptor
        .format
        .guaranteed_format_features(wgpu::Features::empty())
        .allowed_usages
        .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
  }
}
