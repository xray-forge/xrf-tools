use xrf_renderer_core::{GraphTexture, UniformBinding};

use crate::feature::scene::statics::draw::static_draw_args::StaticDrawArgs;
use crate::feature::weather::water::draw::water_groups::WaterGroups;
use crate::feature::weather::water::indirect::water_indirect_args::WaterIndirectArgs;
use crate::feature::weather::water::water_uniform::WaterUniform;

/// What the frame's water passes share once declared: the uniforms, both skies, the nearest water, the cull's argument
/// buffers, the groups below the passes' own, and for the refractive water the arguments its depth pass sets where any
/// of it shows.
pub(crate) struct WaterFrameHandles<'a> {
  pub uniform: UniformBinding<WaterUniform>,
  pub skies: [GraphTexture; 2],
  pub nearest: GraphTexture,
  pub args: StaticDrawArgs,
  pub groups: WaterGroups<'a>,
  pub drawn: Option<WaterIndirectArgs>,
}
