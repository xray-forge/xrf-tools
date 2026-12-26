use crate::graph::record::GraphPass;
use crate::graph::resource::{GraphBuffer, GraphTexture};

/// Surviving pass with its merged render pass and every resource its recording can reach.
pub(crate) struct CompiledPass<'a> {
  pub pass: GraphPass<'a>,
  /// Index of the merged render pass it draws in; `None` for a compute or encoder pass.
  pub render_pass: Option<usize>,
  pub textures: Vec<GraphTexture>,
  pub buffers: Vec<GraphBuffer>,
}
