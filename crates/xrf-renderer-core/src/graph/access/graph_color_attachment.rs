use crate::graph::access::graph_target::GraphTarget;
use crate::graph::resource::GraphTexture;

/// A raster pass's colour target: one mip of one layer of a texture, cleared or loaded, always stored.
///
/// A texture of several mips or layers must name the mip or layer it draws into (`with_mip_level`, `with_array_layer`):
/// the graph never knows which part an imported view shows, so it refuses an unnamed one rather than draw into the
/// first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphColorAttachment {
  pub(crate) target: GraphTarget,
  pub load: wgpu::LoadOp<wgpu::Color>,
}

impl GraphColorAttachment {
  pub fn new(texture: GraphTexture, load: wgpu::LoadOp<wgpu::Color>) -> Self {
    Self {
      target: GraphTarget::new(texture),
      load,
    }
  }

  pub fn with_mip_level(mut self, mip_level: u32) -> Self {
    self.target.mip_level = Some(mip_level);
    self
  }

  pub fn with_array_layer(mut self, array_layer: u32) -> Self {
    self.target.array_layer = Some(array_layer);
    self
  }
}
