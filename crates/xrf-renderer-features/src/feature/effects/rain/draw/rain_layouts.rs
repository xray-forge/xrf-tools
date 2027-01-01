/// Bind group layouts of the rain's draws: the camera, the rain with its cover and textures, and the refractive drops'
/// look.
#[derive(Clone, Copy)]
pub(super) struct RainLayouts<'a> {
  pub view: &'a wgpu::BindGroupLayout,
  pub rain: &'a wgpu::BindGroupLayout,
  pub look: &'a wgpu::BindGroupLayout,
}
