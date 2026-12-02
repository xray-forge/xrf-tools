/// GPU UI overlay texture: the texture, its bind group with sampler, and the size and sampling it was created for.
pub(crate) struct UiOverlayTexture {
  pub texture: wgpu::Texture,
  pub bind_group: wgpu::BindGroup,
  pub width: u32,
  pub height: u32,
  pub is_nearest: bool,
}
