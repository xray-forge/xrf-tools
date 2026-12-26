use crate::graph::GraphBuffer;
use crate::param::pass_binding::PassBinding;
use crate::param::pass_resources::PassResources;
use crate::shader::ShaderType;

/// Field bound by `#[uniform]`: a value read at a dynamic offset into a buffer.
pub trait UniformField {
  type Value: ShaderType;

  fn get_binding<'r>(&'r self, resources: &dyn PassResources<'r>) -> PassBinding<'r>;

  fn get_dynamic_offset(&self) -> u32;

  /// Returns the graph buffer holding the value, which the pass declares as a uniform read.
  ///
  /// Returns `None` for a value in the upload ring, which the graph does not track.
  fn get_graph_buffer(&self) -> Option<GraphBuffer>;
}
