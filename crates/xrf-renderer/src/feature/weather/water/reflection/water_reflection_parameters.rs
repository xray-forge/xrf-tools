use xrf_renderer_core::{GraphTexture, PassParameters, StorageArrayMut, StorageValueMut, UniformBinding};

use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::weather::water::refractive::refractive_water_uniform::RefractiveWaterUniform;
use crate::feature::weather::water::water_uniform::WaterUniform;

/// Bindings of the refractive water's reflection and its resolve besides the scene, in group 4, after the request list.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 4)]
pub(crate) struct WaterReflectionParameters<'a> {
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[uniform]
  pub water: UniformBinding<WaterUniform>,
  #[uniform]
  pub refractive: UniformBinding<RefractiveWaterUniform>,
  /// Depth of the G-buffer, which the reflection is marched over.
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(cube, float)]
  pub sky_cube_0: GraphTexture,
  #[texture(cube, float)]
  pub sky_cube_1: GraphTexture,
  #[sampler(filtering)]
  pub sky_clamp: &'a wgpu::Sampler,
  /// Depth of the nearest water at each pixel, from the depth pass; only that surface is drawn.
  #[texture(d2, depth)]
  pub nearest_water: GraphTexture,
  /// Scene before the water, which the reflection reads where its ray hit.
  #[texture(d2, float)]
  pub water_scene: GraphTexture,
  /// History accumulated by the frames before.
  #[texture(d2, float)]
  pub reflection_history: GraphTexture,
  /// Pyramid of the frame's nearest depth, grass included.
  #[texture(d2, unfilterable)]
  pub nearest_depth: GraphTexture,
  /// Material of the G-buffer, whose flags mark plants. The walk meets a plant as a volume, and with every pixel traced
  /// the screen resolves only plants.
  #[texture(d2, unfilterable)]
  pub material_target: GraphTexture,
  /// This frame's reflection with the traced hits, which the resolve accumulates into the history.
  #[texture(d2, unfilterable)]
  pub water_current: GraphTexture,
  /// Records of every pixel for the scene trace, while every pixel is traced (`WaterRays`). The resolve binds an empty
  /// buffer.
  #[storage]
  pub water_rays: StorageArrayMut<u32>,
  /// Word set by every reflection pixel in front of the scene (`WaterVisibility::seen`).
  #[storage]
  pub water_seen: StorageValueMut<u32>,
}
