/// A texture the pool keeps between frames, with its whole view, the bytes it takes and the frame that last drew with
/// it.
pub(crate) struct PooledTexture {
  pub texture: wgpu::Texture,
  pub view: wgpu::TextureView,
  pub bytes: u64,
  pub last_frame: u64,
}
