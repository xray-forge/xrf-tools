use xrf_renderer_core::{GraphTexture, UniformBinding};

use crate::feature::scene::statics::draw::static_draw_args::StaticDrawArgs;
use crate::feature::weather::water::draw::water_groups::WaterGroups;
use crate::feature::weather::water::indirect::water_indirect_args::WaterIndirectArgs;
use crate::feature::weather::water::water_uniform::WaterUniform;

/// Resources that the frame's water passes share: the uniform, both skies, the nearest water, the cull's argument
/// buffers and the lower bind groups. The refractive water adds the indirect arguments that its depth pass sets.
pub(crate) struct WaterFrameHandles<'a> {
  pub uniform: UniformBinding<WaterUniform>,
  pub skies: [GraphTexture; 2],
  pub nearest: GraphTexture,
  pub args: StaticDrawArgs,
  pub groups: WaterGroups<'a>,
  pub drawn: Option<WaterIndirectArgs>,
}
