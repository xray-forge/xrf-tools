use xrf_renderer_core::{PassParameters, StorageValue, UniformBinding};

use crate::feature::effects::flares::flare_uniform::FlareUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings of the flares' draw: the lens flare, the sun's measured visibility, the sampler, and the frame's lighting,
/// whose display settings bring the flares' pictures into the scene.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct FlareDrawParameters<'a> {
  #[uniform]
  pub flares: UniformBinding<FlareUniform>,
  #[storage]
  pub state: StorageValue<[f32; 4]>,
  #[sampler(filtering)]
  pub flare_sampler: &'a wgpu::Sampler,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
}
