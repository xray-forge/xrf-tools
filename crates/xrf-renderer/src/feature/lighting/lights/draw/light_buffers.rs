use xrf_renderer_core::{GraphBuffer, UniformBinding};

use crate::feature::lighting::lights::lights_uniform::LightsUniform;
use crate::feature::lighting::lights::tiles::light_tile_list::LightTileList;

/// A frame's lights in the graph: the records, the clusters' counts and items, the uniform they are binned and drawn
/// by, and the tiles of the frame they may reach.
#[derive(Clone, Copy)]
pub(crate) struct LightBuffers {
  pub records: GraphBuffer,
  pub counts: GraphBuffer,
  pub items: GraphBuffer,
  pub uniform: UniformBinding<LightsUniform>,
  pub tiles: LightTileList,
}
