use crate::graph::{GraphBuffer, GraphResolvedTexture, GraphTexture};

/// Resources that pass parameters resolve against while recording: those the pass declared, and the upload ring's
/// buffer.
pub trait PassResources<'r> {
  fn get_texture(&self, texture: GraphTexture) -> GraphResolvedTexture<'r>;

  fn get_buffer(&self, buffer: GraphBuffer) -> &'r wgpu::Buffer;

  fn get_upload_buffer(&self) -> &'r wgpu::Buffer;
}
