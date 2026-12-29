use crate::window::backdrop::backdrop_uniform::BackdropUniform;

/// Page backdrop resources of one window: its uniform and last written value, so an unchanged backdrop writes nothing,
/// and its bind group.
pub(crate) struct WindowBackdrop {
  pub uniform: wgpu::Buffer,
  pub bind_group: wgpu::BindGroup,
  pub written: Option<BackdropUniform>,
}
