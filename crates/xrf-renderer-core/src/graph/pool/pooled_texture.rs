/// Pooled texture with its whole view, its size in bytes and the last frame that used it.
pub(crate) struct PooledTexture {
  pub texture: wgpu::Texture,
  pub view: wgpu::TextureView,
  pub bytes: u64,
  pub last_frame: u64,
}
