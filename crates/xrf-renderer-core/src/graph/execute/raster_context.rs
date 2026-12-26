use crate::graph::execute::graph_pass_scope::GraphPassScope;
use crate::graph::execute::graph_resolved_texture::GraphResolvedTexture;
use crate::graph::resource::{GraphBuffer, GraphTexture};
use crate::param::PassParameters;

/// Recording context of a raster pass: the open render pass, perhaps shared with neighbouring passes, and the resources
/// it declared.
pub struct RasterContext<'c> {
  pub(crate) pass: &'c mut wgpu::RenderPass<'static>,
  pub(crate) scope: GraphPassScope<'c>,
}

impl<'c> RasterContext<'c> {
  pub fn get_pass(&mut self) -> &mut wgpu::RenderPass<'static> {
    self.pass
  }

  pub fn get_texture(&self, texture: GraphTexture) -> GraphResolvedTexture<'c> {
    self.scope.get_texture(texture)
  }

  pub fn get_buffer(&self, buffer: GraphBuffer) -> &'c wgpu::Buffer {
    self.scope.get_buffer(buffer)
  }

  /// Binds the bind group of `parameters` at the group they declare, with their dynamic offsets.
  pub fn bind<P: PassParameters>(&mut self, parameters: &P) {
    self.bind_at(P::GROUP, parameters);
  }

  /// Binds the bind group of `parameters` at `index`, for a pipeline with their layout at another index.
  pub fn bind_at<P: PassParameters>(&mut self, index: u32, parameters: &P) {
    let (group, offsets) = self.scope.get_bind_group(parameters);

    self.pass.set_bind_group(index, &group, &offsets);
  }
}
