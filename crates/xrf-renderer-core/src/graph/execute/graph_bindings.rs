use xrf_collections::HashMap;

use crate::graph::execute::graph_resolved_texture::GraphResolvedTexture;
use crate::graph::frame_graph::FrameGraph;
use crate::graph::resource::{GraphBuffer, GraphBufferDescriptor, GraphTexture, GraphTextureDescriptor};

/// Real resources behind a graph's imports, given at execution.
#[derive(Default)]
pub struct GraphBindings<'r> {
  pub(crate) textures: HashMap<GraphTexture, GraphResolvedTexture<'r>>,
  pub(crate) buffers: HashMap<GraphBuffer, &'r wgpu::Buffer>,
}

impl<'r> GraphBindings<'r> {
  pub fn new() -> Self {
    Self::default()
  }

  /// Binds an imported texture to its view and texture for this frame.
  pub fn bind_texture(&mut self, texture: GraphTexture, resolved: GraphResolvedTexture<'r>) -> &mut Self {
    self.textures.insert(texture, resolved);
    self
  }

  /// Binds an imported buffer to its buffer for this frame.
  pub fn bind_buffer(&mut self, buffer: GraphBuffer, resolved: &'r wgpu::Buffer) -> &mut Self {
    self.buffers.insert(buffer, resolved);
    self
  }

  /// Imports the texture behind `view` into `graph` with its own descriptor, and binds it to that view.
  ///
  /// A pass reading the texture binds `view`. A render pass drawing into a texture of several mips or layers uses the
  /// mip and layer its attachment names instead, whatever `view` shows, so import an array whole.
  pub fn import_view(
    &mut self,
    graph: &mut FrameGraph<'_>,
    label: &'static str,
    view: &'r wgpu::TextureView,
  ) -> GraphTexture {
    let resolved: GraphResolvedTexture<'r> = GraphResolvedTexture::from_view(view);
    let texture: GraphTexture = graph.import_texture(GraphTextureDescriptor::from_texture(label, resolved.texture));

    self.bind_texture(texture, resolved);
    texture
  }

  /// Imports `buffer` into `graph` at its full size and binds it.
  pub fn import_buffer(
    &mut self,
    graph: &mut FrameGraph<'_>,
    label: &'static str,
    buffer: &'r wgpu::Buffer,
  ) -> GraphBuffer {
    let imported: GraphBuffer = graph.import_buffer(GraphBufferDescriptor::new(label, buffer.size()));

    self.bind_buffer(imported, buffer);
    imported
  }
}
