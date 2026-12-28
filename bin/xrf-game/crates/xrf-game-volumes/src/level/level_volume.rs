use xray_spawn::SpawnId;
use xrf_math::glam::Vec3;

use crate::shape::volume_shape::VolumeShape;

/// Volume of a level, the space that any of its shapes takes.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelVolume {
  /// Spawn entry of the object it belongs to.
  pub spawn_id: SpawnId,
  pub shapes: Vec<VolumeShape>,
}

impl LevelVolume {
  /// Returns whether `point` is inside.
  pub fn contains(&self, point: Vec3) -> bool {
    self.shapes.iter().any(|shape| shape.contains(point))
  }
}
