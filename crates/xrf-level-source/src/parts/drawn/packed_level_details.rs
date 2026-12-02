use xrf_material::XraySurfaceDescriptor;
use xrf_visual::DetailsPackage;

use crate::parts::LevelTextureReference;

/// Packed and dressed level grass.
pub struct PackedLevelDetails {
  pub package: DetailsPackage,
  pub surfaces: Vec<XraySurfaceDescriptor>,
  pub textures: Vec<LevelTextureReference>,
}
