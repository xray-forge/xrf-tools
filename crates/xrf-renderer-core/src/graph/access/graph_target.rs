use std::hash::{Hash, Hasher};

use crate::graph::resource::GraphTexture;

/// The one mip of one layer of a texture a render pass draws into: two targets are equal where they are the same texels,
/// whether or not each names them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GraphTarget {
  pub texture: GraphTexture,
  /// The mip and the layer named; none names the first, which only a texture of one allows.
  pub mip_level: Option<u32>,
  pub array_layer: Option<u32>,
}

impl GraphTarget {
  pub(crate) fn new(texture: GraphTexture) -> Self {
    Self {
      texture,
      mip_level: None,
      array_layer: None,
    }
  }

  pub(crate) fn get_mip_level(self) -> u32 {
    self.mip_level.unwrap_or(0)
  }

  pub(crate) fn get_array_layer(self) -> u32 {
    self.array_layer.unwrap_or(0)
  }
}

impl PartialEq for GraphTarget {
  fn eq(&self, other: &Self) -> bool {
    self.texture == other.texture
      && self.get_mip_level() == other.get_mip_level()
      && self.get_array_layer() == other.get_array_layer()
  }
}

impl Eq for GraphTarget {}

impl Hash for GraphTarget {
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.texture.hash(state);
    self.get_mip_level().hash(state);
    self.get_array_layer().hash(state);
  }
}
