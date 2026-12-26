use xrf_renderer_core::{GraphTexture, PassParameters};

/// Bindings of the sky cube smoothing: the weather's cube, its sampler, and the six faces of the copy.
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
