/// Inputs of one frame's grass draws: the model arenas, the draw arguments the cull wrote, and the model count.
pub(crate) struct GrassDraws<'a> {
  pub positions: &'a wgpu::Buffer,
  pub uvs: &'a wgpu::Buffer,
  pub indices: &'a wgpu::Buffer,
  pub args: &'a wgpu::Buffer,
  pub models: u32,
}
