use crate::graph::access::graph_target::GraphTarget;
use crate::graph::resource::GraphTexture;

/// A raster pass's depth target: one mip of one layer, cleared, loaded, or only read.
///
/// As for a colour target (`GraphColorAttachment`), a texture of several mips or layers must name the one drawn into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphDepthAttachment {
  pub(crate) target: GraphTarget,
  pub load: wgpu::LoadOp<f32>,
  /// Tested against but never written, so the same depth may be sampled meanwhile.
  pub is_read_only: bool,
}

impl GraphDepthAttachment {
  pub fn new(texture: GraphTexture, load: wgpu::LoadOp<f32>) -> Self {
    Self {
      target: GraphTarget::new(texture),
      load,
      is_read_only: false,
    }
  }

  /// Depth tested but not written; it keeps what it holds.
  pub fn new_read_only(texture: GraphTexture) -> Self {
    Self {
      is_read_only: true,
      ..Self::new(texture, wgpu::LoadOp::Load)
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

  /// Whether it targets the same texels the same way as another, whatever either does to them first.
  pub fn is_same_target(&self, other: &Self) -> bool {
    self.target == other.target && self.is_read_only == other.is_read_only
  }
}
