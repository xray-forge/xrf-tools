use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings of the reflections' scene pass, for either source of its rays (`SceneListParameters` or
/// `WaterRayParameters`).
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct ReflectionSceneParameters<'a> {
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[texture(d3, float)]
  pub material_lut: GraphTexture,
  #[sampler(filtering)]
  pub lut_sampler: &'a wgpu::Sampler,
  /// Exposure at which a water's hit is tonemapped.
  #[storage]
  pub exposure: StorageValue<ExposureState>,
  /// Traced reflection of the surfaces, or the water's reflection.
  #[storage_texture(d2, rgba16float, write)]
  pub traced_out: GraphTexture,
  /// End reasons of the surfaces' rays, unused for the water.
  #[storage_texture(d2, r32float, write)]
  pub ends_out: GraphTexture,
  /// Scene and depth from which a hit the screen showed is read: the last frame's for the surfaces, and this frame's,
  /// copied before the water drew, for the water.
  #[texture(d2, float)]
  pub screen_scene: GraphTexture,
  #[texture(d2, depth)]
  pub screen_depth: GraphTexture,
}
