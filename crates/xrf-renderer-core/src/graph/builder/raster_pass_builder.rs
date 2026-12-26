use crate::graph::access::{GraphBufferAccess, GraphColorAttachment, GraphDepthAttachment, GraphTextureAccess};
use crate::graph::builder::graph_pass_declaration::GraphPassDeclaration;
use crate::graph::execute::RasterContext;
use crate::graph::frame_graph::FrameGraph;
use crate::graph::record::GraphPassWork;
use crate::graph::resource::{GraphBuffer, GraphTexture};
use crate::param::PassParameters;

/// Builder of a raster pass: its attachments and accesses, then its draws.
#[must_use = "a pass is declared only by its `record`"]
pub struct RasterPassBuilder<'g, 'a> {
  graph: &'g mut FrameGraph<'a>,
  declaration: GraphPassDeclaration,
  colors: Vec<GraphColorAttachment>,
  depth: Option<GraphDepthAttachment>,
}

impl<'g, 'a> RasterPassBuilder<'g, 'a> {
  pub(crate) fn new(graph: &'g mut FrameGraph<'a>, name: &'static str) -> Self {
    Self {
      graph,
      declaration: GraphPassDeclaration::new(name),
      colors: Vec::new(),
      depth: None,
    }
  }

  /// Adds the next colour attachment, in attachment order.
  pub fn color(mut self, attachment: GraphColorAttachment) -> Self {
    self.colors.push(attachment);
    self
  }

  /// Sets the depth attachment, written or read-only.
  pub fn depth(mut self, attachment: GraphDepthAttachment) -> Self {
    self.depth = Some(attachment);
    self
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

  /// Keeps the pass even when nothing reads its draws, for an effect the graph cannot see.
  pub fn keep(mut self) -> Self {
    self.declaration.is_kept = true;
    self
  }

  /// Adds a tag to the pass in the graph's report; the graph itself ignores tags.
  pub fn tag(mut self, tag: &'static str) -> Self {
    self.declaration.tags.push(tag);
    self
  }

  /// Adds the pass to the graph; `record` draws inside the render pass the graph opens on its attachments.
  pub fn record(self, record: impl for<'c> FnOnce(&mut RasterContext<'c>) + Send + 'a) {
    self.declaration.declare(
      self.graph,
      GraphPassWork::Raster {
        colors: self.colors,
        depth: self.depth,
        record: Box::new(record),
      },
    );
  }
}
