use xrf_renderer_core::{GraphTexture, UniformBinding};

use crate::feature::weather::water::indirect::water_indirect_args::WaterIndirectArgs;
use crate::feature::weather::water::reflection::water_reflection::WaterReflection;
use crate::feature::weather::water::refractive::refractive_water_uniform::RefractiveWaterUniform;

/// Resources that the refractive water's reflection is traced and resolved from.
#[derive(Clone, Copy)]
pub(crate) struct WaterReflectionInputs<'a> {
  pub refractive: UniformBinding<RefractiveWaterUniform>,
  /// Copy of the frame before the water.
  pub scene: GraphTexture,
  pub reflection: &'a WaterReflection,
  /// History this frame writes, then the last frame's, which it reads.
  pub written: GraphTexture,
  pub read: GraphTexture,
  /// Indirect arguments of the blur, with no instance when no water is visible this frame.
  pub args: WaterIndirectArgs,
  /// Pyramid of the nearest depth, reduced after every opaque draw, which the rays walk.
  pub nearest_depth: GraphTexture,
}
