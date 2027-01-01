use xrf_math::glam::Vec4;
use xrf_renderer_core::{GraphTexture, PassParameters, StorageArray, UniformBinding};

use crate::feature::effects::lightning::lightning_strike_uniform::LightningStrikeUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings of one of a strike's draws: the strike, its texture, the bolt's model, empty for a glow, and the frame's
/// lighting, whose display settings bring the bolt's pictures into the scene.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct LightningParameters<'a> {
  #[uniform]
  pub strike: UniformBinding<LightningStrikeUniform>,
  #[texture(d2, float)]
  pub strike_texture: GraphTexture,
  #[sampler(filtering)]
  pub strike_sampler: &'a wgpu::Sampler,
  #[storage]
  pub model_vertices: StorageArray<Vec4>,
  #[storage]
  pub model_indices: StorageArray<u32>,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
}
