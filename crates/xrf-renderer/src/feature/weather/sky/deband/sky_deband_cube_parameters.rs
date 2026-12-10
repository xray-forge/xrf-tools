use xrf_renderer_core::{GraphTexture, PassParameters};

/// What smoothing a sky cube reads and writes: the cube as the weather holds it, its sampler, and the copy's six faces.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct SkyDebandCubeParameters<'a> {
  #[texture(cube, float)]
  pub cube: GraphTexture,
  #[sampler(filtering)]
  pub cube_sampler: &'a wgpu::Sampler,
  #[storage_texture(d2_array, rgba16float, write)]
  pub faces: GraphTexture,
}
