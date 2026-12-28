use xrf_game_objects::PlacementKey;
use xrf_math::glam::Vec3;

use crate::shape::volume_shape::VolumeShape;

/// Volume of a level, the space that any of its shapes takes.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelVolume {
  /// Placement of the object it belongs to.
  pub placement: PlacementKey,
  pub shapes: Vec<VolumeShape>,
}

impl LevelVolume {
  /// Returns whether `point` is inside.
  pub fn contains(&self, point: Vec3) -> bool {
    self.shapes.iter().any(|shape| shape.contains(point))
  }
}
