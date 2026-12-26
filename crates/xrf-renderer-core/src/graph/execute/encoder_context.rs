use crate::graph::execute::graph_pass_scope::GraphPassScope;
use crate::graph::execute::graph_resolved_texture::GraphResolvedTexture;
use crate::graph::resource::{GraphBuffer, GraphTexture};

/// Recording context of an encoder pass: the encode group's encoder and the resources it declared.
pub struct EncoderContext<'c> {
  pub(crate) encoder: &'c mut wgpu::CommandEncoder,
  pub(crate) scope: GraphPassScope<'c>,
  pub(crate) handed: Vec<wgpu::CommandBuffer>,
}

impl<'c> EncoderContext<'c> {
  pub fn get_encoder(&mut self) -> &mut wgpu::CommandEncoder {
    self.encoder
  }

  /// Hands over commands recorded outside the graph, submitted after everything this and earlier passes recorded and
  /// before the later passes.
  pub fn hand_over(&mut self, commands: wgpu::CommandBuffer) {
    self.handed.push(commands);
  }

  pub fn get_texture(&self, texture: GraphTexture) -> GraphResolvedTexture<'c> {
    self.scope.get_texture(texture)
  }

  pub fn get_buffer(&self, buffer: GraphBuffer) -> &'c wgpu::Buffer {
    self.scope.get_buffer(buffer)
  }
}
