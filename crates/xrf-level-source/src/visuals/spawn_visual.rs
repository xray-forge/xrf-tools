use std::sync::Arc;

use xrf_error::XrfError;
use xrf_material::XraySurfaceDescriptor;
use xrf_visual::{VisualPackage, VisualRestPose};

use crate::parts::LevelTextureReference;

/// Spawned object visual: packed, posed at rest and dressed.
pub struct SpawnVisual {
  pub package: VisualPackage,
  /// First frame of the requested cycle (`idle` by default), or the bind pose; `None` without bones.
  pub rest: Option<Arc<VisualRestPose>>,
  /// Surface of each submesh, in order.
  pub surfaces: Vec<XraySurfaceDescriptor>,
  /// Resolved textures of the surfaces: each base with its bump pair and detail.
  pub textures: Vec<LevelTextureReference>,
  /// Why an authored model is refused, for which a placeholder box is drawn; `None` for a visual drawn as it is.
  pub refusal: Option<XrfError>,
}
