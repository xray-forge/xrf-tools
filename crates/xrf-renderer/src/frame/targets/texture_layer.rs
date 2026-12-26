use xrf_renderer_core::GraphTexture;

/// One layer of a layered texture in the frame graph.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TextureLayer {
  pub texture: GraphTexture,
  pub layer: u32,
}

impl TextureLayer {
  /// Returns the copy description of a whole `layer` of `texture`.
  pub(crate) fn get_copy(texture: &wgpu::Texture, layer: u32) -> wgpu::TexelCopyTextureInfo<'_> {
    wgpu::TexelCopyTextureInfo {
      texture,
      mip_level: 0,
      origin: wgpu::Origin3d { x: 0, y: 0, z: layer },
      aspect: wgpu::TextureAspect::All,
    }
  }
}
