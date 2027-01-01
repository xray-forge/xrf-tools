/// Bind group layouts of the static G-buffer's pipelines: the camera's, the textures', the static draw's and, for the
/// helper marks, the marked models'.
#[derive(Clone, Copy)]
pub(in crate::feature::scene::statics::gbuffer) struct GBufferLayouts<'a> {
  pub view: &'a wgpu::BindGroupLayout,
  pub texture: &'a wgpu::BindGroupLayout,
  pub draw: &'a wgpu::BindGroupLayout,
  pub marks: &'a wgpu::BindGroupLayout,
}
