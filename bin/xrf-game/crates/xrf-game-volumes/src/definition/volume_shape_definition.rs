use xrf_game_definition::Definition;
use xrf_math::glam::{Mat3, Vec3};

use crate::part::volume_part_shape::VolumePartShape;

/// Shape of a volume, a ball with a `radius` or a box with a `size`.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct VolumeShapeDefinition {
  /// Center in the object's own space.
  #[field(default = "0, 0, 0", unit = "metres")]
  pub center: Vec3,
  /// Radius, which makes it a ball.
  #[field(above = 0, unit = "metres")]
  pub radius: Option<f32>,
  /// Whole sides along the object's own axes, which make it a box.
  #[field(above = 0, unit = "metres")]
  pub size: Option<Vec3>,
}

impl VolumeShapeDefinition {
  /// Creates the shape; `None` for one with neither a radius nor a size, or with both.
  pub fn create_shape(&self) -> Option<VolumePartShape> {
    match (self.radius, self.size) {
      (Some(radius), None) => Some(VolumePartShape::Sphere {
        center: self.center,
        radius,
      }),
      (None, Some(size)) => Some(VolumePartShape::Box {
        center: self.center,
        sides: Mat3::from_diagonal(size),
      }),
      _ => None,
    }
  }
}
