use crate::graph::execute::{GraphBindings, GraphRuntime};
use crate::graph::frame_graph::FrameGraph;

/// Everything a frame's passes are declared with: the graph, the bindings of its imports, and the runtime holding
/// uploads and caches.
pub struct GraphDeclaration<'g, 'a> {
  pub graph: &'g mut FrameGraph<'a>,
  pub bindings: &'g mut GraphBindings<'a>,
  pub runtime: &'g mut GraphRuntime,
}

impl<'g, 'a> GraphDeclaration<'g, 'a> {
  pub fn new(
    graph: &'g mut FrameGraph<'a>,
    bindings: &'g mut GraphBindings<'a>,
    runtime: &'g mut GraphRuntime,
  ) -> Self {
    Self {
      graph,
      bindings,
      runtime,
    }
  }
}
