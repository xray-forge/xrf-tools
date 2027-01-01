use crate::feature::page::backdrop::backdrop_uniform::BackdropUniform;

/// Page backdrop resources of one window: its uniform and last written value, so an unchanged backdrop writes nothing,
/// and its bind group.
pub struct WindowBackdrop {
  pub uniform: wgpu::Buffer,
  pub bind_group: wgpu::BindGroup,
  pub written: Option<BackdropUniform>,
}
