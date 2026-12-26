use xrf_renderer_core::{GraphBuffer, UniformBinding};

use crate::feature::scene::grass::trace::trace_grass_uniform::TraceGrassUniform;

/// Grass bindings of a traced hit this frame (`TraceParameters`' grass), with an empty buffer where the frame has none.
///
/// The slots, the models and their average colours cover a terrain hit; the cards near the eye have holes a ray passes.
#[derive(Clone, Copy)]
pub(crate) struct TracedGrass {
  pub grid: GraphBuffer,
  pub slots: GraphBuffer,
  pub models: GraphBuffer,
  pub colours: GraphBuffer,
  pub uniform: UniformBinding<TraceGrassUniform>,
  pub cards: GraphBuffer,
}
