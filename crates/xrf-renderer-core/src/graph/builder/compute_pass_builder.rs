use crate::graph::access::{GraphBufferAccess, GraphTextureAccess};
use crate::graph::builder::graph_pass_declaration::GraphPassDeclaration;
use crate::graph::execute::ComputeContext;
use crate::graph::frame_graph::FrameGraph;
use crate::graph::record::GraphPassWork;
use crate::graph::resource::{GraphBuffer, GraphTexture};
use crate::param::PassParameters;

/// Builder of a compute pass: its accesses, then its dispatches.
#[must_use = "a pass is declared only by its `record`"]
pub struct ComputePassBuilder<'g, 'a> {
  graph: &'g mut FrameGraph<'a>,
  declaration: GraphPassDeclaration,
}

impl<'g, 'a> ComputePassBuilder<'g, 'a> {
  pub(crate) fn new(graph: &'g mut FrameGraph<'a>, name: &'static str) -> Self {
    Self {
      graph,
      declaration: GraphPassDeclaration::new(name),
    }
  }

  /// Declares an access to `texture`; the recording can reach only declared resources.
  pub fn texture(mut self, texture: GraphTexture, access: GraphTextureAccess) -> Self {
    self.declaration.textures.push((texture, access));
    self
  }

  /// Declares an access to `buffer`; the recording can reach only declared resources.
  pub fn buffer(mut self, buffer: GraphBuffer, access: GraphBufferAccess) -> Self {
    self.declaration.buffers.push((buffer, access));
    self
  }

  /// Declares every access of `parameters`, so the recording can bind them.
  pub fn parameters(mut self, parameters: &impl PassParameters) -> Self {
    self.declaration.textures.extend(parameters.list_texture_accesses());
    self.declaration.buffers.extend(parameters.list_buffer_accesses());
    self
  }

  /// Keeps the pass even when nothing reads its writes, for an effect the graph cannot see.
  pub fn keep(mut self) -> Self {
    self.declaration.is_kept = true;
    self
  }

  /// Adds a tag to the pass in the graph's report; the graph itself ignores tags.
  pub fn tag(mut self, tag: &'static str) -> Self {
    self.declaration.tags.push(tag);
    self
  }

  /// Adds the pass to the graph; `record` dispatches inside the compute pass the graph opens.
  pub fn record(self, record: impl for<'c> FnOnce(&mut ComputeContext<'c>) + Send + 'a) {
    self.declaration.declare(
      self.graph,
      GraphPassWork::Compute {
        record: Box::new(record),
      },
    );
  }
}
