use xrf_renderer_core::GraphBuffer;

use crate::feature::scene::grass::build::grass_planting_parameters::GrassPlantingParameters;
use crate::feature::scene::grass::build::grass_ring_parameters::GrassRingParameters;
use crate::feature::scene::grass::build::grass_sort_parameters::GrassSortParameters;
use crate::feature::scene::grass::draw::grass_draw_parameters::GrassDrawParameters;

/// Grass planting as one frame's graph binds it: the ring, the lists, the sort's dispatch, what the draw reads, and the
/// draw arguments and counts the cull writes.
#[derive(Clone, Copy)]
pub(crate) struct GrassPlanting {
  pub ring: GrassRingParameters,
  pub planting: GrassPlantingParameters,
  pub sort: GrassSortParameters,
  pub draw: GrassDrawParameters,
  pub args: GraphBuffer,
  pub counts: GraphBuffer,
}
