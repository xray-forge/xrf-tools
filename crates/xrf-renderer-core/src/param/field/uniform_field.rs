use crate::graph::GraphBuffer;
use crate::param::pass_binding::PassBinding;
use crate::param::pass_resources::PassResources;
use crate::shader::ShaderType;

/// A field `#[uniform]` binds: a value read at a dynamic offset into a buffer.
pub trait UniformField {
  type Value: ShaderType;

  fn get_binding<'r>(&'r self, resources: &dyn PassResources<'r>) -> PassBinding<'r>;

  fn get_dynamic_offset(&self) -> u32;

  /// The graph buffer the value lies in, which the pass is declared to read as a uniform; none for one in the upload
  /// ring, which the graph does not track.
  fn get_graph_buffer(&self) -> Option<GraphBuffer>;
}
