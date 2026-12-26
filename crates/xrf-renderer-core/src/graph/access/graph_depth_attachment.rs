use crate::graph::access::graph_target::GraphTarget;
use crate::graph::resource::GraphTexture;

/// Depth target of a raster pass: one mip of one layer, cleared, loaded, or only read.
///
/// A texture of several mips or layers must name the one drawn into, as for a
/// [`GraphColorAttachment`](crate::GraphColorAttachment).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphDepthAttachment {
  pub(crate) target: GraphTarget,
  pub load: wgpu::LoadOp<f32>,
  /// Whether depth is tested but never written, so the pass may also sample it.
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

  /// Creates a target that is tested but not written and keeps its contents.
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

  /// Returns whether both target the same texels with the same write access, ignoring their load operations.
  pub fn is_same_target(&self, other: &Self) -> bool {
    self.target == other.target && self.is_read_only == other.is_read_only
  }
}
