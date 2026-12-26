use xrf_renderer_core::{GraphBuffer, UniformBinding};

use crate::feature::lighting::lights::lights_uniform::LightsUniform;

/// A frame's lights in the graph: the records, the clusters' counts and items, and the uniform they are binned and
/// drawn by.
#[derive(Clone, Copy)]
pub(crate) struct LightBuffers {
  pub records: GraphBuffer,
  pub counts: GraphBuffer,
  pub items: GraphBuffer,
  pub uniform: UniformBinding<LightsUniform>,
}
