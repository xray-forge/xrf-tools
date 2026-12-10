use xrf_renderer_core::{GraphTexture, UniformBinding};

use crate::feature::weather::water::indirect::water_indirect_args::WaterIndirectArgs;
use crate::feature::weather::water::reflection::water_reflection::WaterReflection;
use crate::feature::weather::water::refractive::refractive_water_uniform::RefractiveWaterUniform;

/// What the refractive water's reflection is traced and resolved from.
#[derive(Clone, Copy)]
pub(crate) struct WaterReflectionInputs<'a> {
  pub refractive: UniformBinding<RefractiveWaterUniform>,
  /// The frame copied before the water.
  pub scene: GraphTexture,
  pub reflection: &'a WaterReflection,
  /// The history this frame writes, and the last one's, which it reads.
  pub written: GraphTexture,
  pub read: GraphTexture,
  /// What its blur is drawn by: nothing where none of the water shows this frame.
  pub args: WaterIndirectArgs,
  /// The frame's nearest depth reduced once every opaque kind drew, which its rays walk.
  pub nearest_depth: GraphTexture,
}
