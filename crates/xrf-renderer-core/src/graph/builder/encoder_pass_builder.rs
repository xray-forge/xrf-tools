use crate::graph::access::{GraphBufferAccess, GraphTextureAccess};
use crate::graph::builder::graph_pass_declaration::GraphPassDeclaration;
use crate::graph::execute::EncoderContext;
use crate::graph::frame_graph::FrameGraph;
use crate::graph::record::GraphPassWork;
use crate::graph::resource::{GraphBuffer, GraphTexture};

/// Builder of an encoder pass: its accesses, then the commands it records on the encoder.
#[must_use = "a pass is declared only by its `record`"]
pub struct EncoderPassBuilder<'g, 'a> {
  graph: &'g mut FrameGraph<'a>,
  declaration: GraphPassDeclaration,
  is_bridge: bool,
}

impl<'g, 'a> EncoderPassBuilder<'g, 'a> {
  pub(crate) fn new(graph: &'g mut FrameGraph<'a>, name: &'static str) -> Self {
    Self {
      graph,
      declaration: GraphPassDeclaration::new(name),
      is_bridge: false,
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

  /// Marks the pass as a bridge, which opens its own render and compute passes and is never culled.
  ///
  /// The graph cannot check the accesses a bridge declares.
  pub fn bridge(mut self) -> Self {
    self.is_bridge = true;
    self
  }

  /// Adds the pass to the graph; `record` records into the encode group's encoder.
  pub fn record(self, record: impl for<'c> FnOnce(&mut EncoderContext<'c>) + Send + 'a) {
    self.declaration.declare(
      self.graph,
      GraphPassWork::Encoder {
        is_bridge: self.is_bridge,
        record: Box::new(record),
      },
    );
  }
}
