use xrf_math::glam::Vec4;
use xrf_renderer_core::{GraphTexture, PassParameters, StorageArray, UniformBinding};

use crate::feature::effects::thunder::thunder_uniform::ThunderUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings of one of a strike's draws: the strike, its texture, the bolt's model, empty for a glow, and the frame's
/// lighting, whose display settings bring the bolt's pictures into the scene.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct ThunderParameters<'a> {
  #[uniform]
  pub thunder: UniformBinding<ThunderUniform>,
  #[texture(d2, float)]
  pub thunder_texture: GraphTexture,
  #[sampler(filtering)]
  pub thunder_sampler: &'a wgpu::Sampler,
  #[storage]
  pub model_vertices: StorageArray<Vec4>,
  #[storage]
  pub model_indices: StorageArray<u32>,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
}
